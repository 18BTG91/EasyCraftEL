use std::io::{self, Read};

const HEADER_BYTES: usize = 0x80;
const MAX_PAYLOAD_BYTES: usize = 32 * 1024 * 1024;

pub fn records_at(payload: &[u8], mut offset: usize) -> impl Iterator<Item = (usize, u32, &[u8])> {
    std::iter::from_fn(move || {
        let remaining = payload.get(offset..)?;
        let length = u32::from_le_bytes(remaining.get(..4)?.try_into().ok()?) as usize;
        if length < 8 {
            return None;
        }
        let record = remaining.get(..length)?;
        let tag = u32::from_le_bytes(record[4..8].try_into().ok()?);
        let position = offset;
        offset += length;
        Some((position, tag, record))
    })
}

pub fn entity_start(payload: &[u8]) -> Option<usize> {
    let marked_group = records_at(payload, 0x100)
        .filter(|(_, tag, record)| is_group_header(*tag, record))
        .find_map(|(offset, _, record)| {
            let marker = offset + record.len();
            payload
                .get(marker..)?
                .starts_with(&[5, 0, 0, 0, 0])
                .then_some(marker + 5)
        });
    marked_group.or_else(|| {
        records_at(payload, 0x100)
            .find(|(_, tag, _)| matches!(tag & 0x00ff_ffff, 2..=7))
            .map(|(offset, _, _)| offset)
    })
}

fn is_symbol_header(tag: u32, record: &[u8]) -> bool {
    tag >> 24 != 0 && tag & 0x00ff_ffff == 0x29 && record.len() == 96
}

fn is_group_header(tag: u32, record: &[u8]) -> bool {
    is_symbol_header(tag, record)
        || tag >> 24 != 0 && matches!((tag & 0x00ff_ffff, record.len()), (0x11, 30) | (0x12, 28))
}

pub struct EntityGroup {
    pub start: usize,
    pub end: usize,
    pub separator: Option<u8>,
}

pub fn group_name(payload: &[u8], group: &EntityGroup) -> Option<String> {
    let start = group.start.checked_sub(101)?;
    let header = payload.get(start..start + 96)?;
    let tag = u32::from_le_bytes(header[4..8].try_into().ok()?);
    if !is_symbol_header(tag, header) || header[..4] != 96_u32.to_le_bytes() {
        return None;
    }
    let name = header[32..].split(|byte| *byte == 0).next()?;
    if name.is_empty() || name.iter().any(|byte| matches!(byte, 0..=31 | 127..=159)) {
        return None;
    }
    Some(name.iter().copied().map(char::from).collect())
}

pub fn leading_geometry(payload: &[u8]) -> Option<EntityGroup> {
    let mut start = None;
    for (offset, tag, record) in records_at(payload, 0x100) {
        if is_group_header(tag, record) {
            let marker = offset + record.len();
            if !payload.get(marker..)?.starts_with(&[5, 0, 0, 0, 0]) {
                continue;
            }
            return Some(EntityGroup {
                start: start?,
                end: offset,
                separator: None,
            });
        }
        if start.is_none() && matches!(tag & 0x00ff_ffff, 2..=7) {
            start = Some(offset);
        }
    }
    None
}

pub fn translated_insert(tag: u32, record: &[u8]) -> Option<(u8, [f32; 2])> {
    if tag != 0x07000004
        || record.len() != 47
        || record.get(28..30)? != [1, 0xa0]
        || record.get(31..39)? != [0; 8]
    {
        return None;
    }
    let position = [
        f32::from_le_bytes(record[39..43].try_into().ok()?),
        f32::from_le_bytes(record[43..47].try_into().ok()?),
    ];
    position
        .iter()
        .all(|coordinate| coordinate.is_finite())
        .then_some((record[30], position))
}

pub fn entity_groups(payload: &[u8]) -> impl Iterator<Item = EntityGroup> + '_ {
    let mut next = entity_start(payload);
    std::iter::from_fn(move || {
        let start = next.take()?;
        let end = records_at(payload, start)
            .last()
            .map_or(start, |(offset, _, record)| offset + record.len());
        let tail = payload.get(end..)?;
        let separator = tail
            .strip_prefix(&[5, 0, 0, 0])
            .and_then(|tail| tail.first())
            .copied();
        if separator == Some(1) {
            next = records_at(payload, end + 5)
                .find(|(_, tag, record)| is_group_header(*tag, record))
                .and_then(|(offset, _, record)| {
                    let marker = offset + record.len();
                    payload
                        .get(marker..)?
                        .starts_with(&[5, 0, 0, 0, 0])
                        .then_some(marker + 5)
                });
        }
        Some(EntityGroup {
            start,
            end,
            separator,
        })
    })
}

/// Top-level geometry that sits after a closed variant group instead of inside one
/// (EasyEL draws it with every variant), as `start..end` record ranges.
pub fn loose_ranges(payload: &[u8]) -> Vec<(usize, usize)> {
    entity_groups(payload)
        .filter(|group| group.separator == Some(1))
        .filter_map(|group| {
            let start = group.end + 5;
            let mut end = start;
            for (offset, tag, record) in records_at(payload, start) {
                if is_group_header(tag, record) {
                    break;
                }
                end = offset + record.len();
            }
            (end > start).then_some((start, end))
        })
        .collect()
}

/// A symbol variant's description record: its layer number (which sheets it belongs
/// on, see `Standard.lyr`) and its name, e.g. `50`, `Jordat uttag (fylld)`.
pub fn symbol_layer(tag: u32, record: &[u8]) -> Option<(u16, String)> {
    if tag & 0x00ff_ffff != 4 || record.get(28..31)? != [1, 0xa0, 0x0f] {
        return None;
    }
    let layer = u16::from_le_bytes(record.get(33..35)?.try_into().ok()?);
    let text = record
        .get(35..)?
        .iter()
        .take_while(|byte| **byte != 0)
        .map(|&byte| char::from(byte))
        .collect();
    (layer != 0).then_some((layer, text))
}

/// A closed polyline drawn solid (flag byte 18 set): its corner points.
pub fn filled_polygon(tag: u32, record: &[u8]) -> Option<Vec<[f32; 2]>> {
    if tag & 0x00ff_ffff != 3 || *record.get(18)? != 1 || *record.get(40)? != 0x80 {
        return None;
    }
    let segments = path_coordinates(tag, record)?;
    Some(segments.iter().map(|&[x, y, _, _]| [x, y]).collect())
}

pub fn line_coordinates(tag: u32, record: &[u8]) -> Option<[f32; 4]> {
    if tag & 0x00ff_ffff != 2 || record.len() != 44 {
        return None;
    }
    let coordinates = std::array::from_fn(|index| {
        let start = 28 + index * 4;
        f32::from_le_bytes(record[start..start + 4].try_into().unwrap())
    });
    coordinates
        .iter()
        .all(|coordinate| coordinate.is_finite())
        .then_some(coordinates)
}

pub fn path_coordinates(tag: u32, record: &[u8]) -> Option<Vec<[f32; 4]>> {
    if tag & 0x00ff_ffff != 3 {
        return None;
    }
    let closed = match *record.get(40)? {
        0 => false,
        0x80 => true,
        _ => return None,
    };
    let count = u16::from_le_bytes(record.get(38..40)?.try_into().ok()?) as usize;
    let vertices = record.get(42..)?;
    if count < 2 || vertices.len() != count * 8 {
        return None;
    }
    let points: Vec<[f32; 2]> = vertices
        .chunks_exact(8)
        .map(|point| {
            [
                f32::from_le_bytes(point[..4].try_into().unwrap()),
                f32::from_le_bytes(point[4..].try_into().unwrap()),
            ]
        })
        .collect();
    if points
        .iter()
        .flatten()
        .any(|coordinate| !coordinate.is_finite())
    {
        return None;
    }
    Some(
        points
            .iter()
            .zip(points.iter().cycle().skip(1))
            .take(if closed && count > 2 {
                count
            } else {
                count - 1
            })
            .map(|(a, b)| [a[0], a[1], b[0], b[1]])
            .collect(),
    )
}

pub fn circle_coordinates(tag: u32, record: &[u8]) -> Option<([f32; 2], f32)> {
    if tag & 0x00ff_ffff != 6 || record.len() != 40 {
        return None;
    }
    let read = |offset| f32::from_le_bytes(record[offset..offset + 4].try_into().unwrap());
    let center = [read(28), read(32)];
    let radius = read(36);
    if !center.iter().all(|coordinate| coordinate.is_finite())
        || !radius.is_finite()
        || radius <= 0.0
        || center
            .iter()
            .any(|coordinate| !(coordinate.abs() + radius).is_finite())
    {
        return None;
    }
    Some((center, radius))
}

pub fn arc_coordinates(tag: u32, record: &[u8]) -> Option<([f32; 2], f32, f32, f32)> {
    if tag & 0x00ff_ffff != 7 || record.len() != 48 {
        return None;
    }
    let ([x, y], radius) = circle_coordinates(6, &record[..40])?;
    // The record stores the start angle and the sweep (counter-clockwise, radians):
    // EasyEL's outlet half circle is start = π, sweep = π, i.e. the lower half.
    let start = f32::from_le_bytes(record[40..44].try_into().ok()?);
    let sweep = f32::from_le_bytes(record[44..48].try_into().ok()?);
    let tau = std::f32::consts::TAU;
    let limit = tau + 1e-3;
    if !(-limit..=limit).contains(&start)
        || !(-limit..=limit).contains(&sweep)
        || sweep.abs() < 1e-6
    {
        return None;
    }
    Some(([x, y], radius, start, sweep.clamp(-tau, tau)))
}

pub fn text_entity(tag: u32, record: &[u8]) -> Option<([f32; 2], f32, String)> {
    let (position, height, text, angle) = rotated_text_entity(tag, record)?;
    (angle == 0.0).then_some((position, height, text))
}

/// A text record with its rotation in radians, counter-clockwise; bytes 46..50 hold
/// it, and zero, a rounding speck (3.6e-7) or a full turn (2π) all come back as 0.
pub fn rotated_text_entity(tag: u32, record: &[u8]) -> Option<([f32; 2], f32, String, f32)> {
    if tag & 0x00ff_ffff != 5 || !matches!(record.get(28..30)?, [0 | 2 | 3, 0]) {
        return None;
    }
    let angle = f32::from_le_bytes(record.get(46..50)?.try_into().ok()?);
    if !angle.is_finite() {
        return None;
    }
    let turn = std::f32::consts::TAU;
    let angle = angle.rem_euclid(turn);
    let angle = if angle < 1e-3 || turn - angle < 1e-3 { 0.0 } else { angle };
    let number = |start| {
        record
            .get(start..start + 4)
            .and_then(|bytes| bytes.try_into().ok())
            .map(f32::from_le_bytes)
            .filter(|value| value.is_finite())
    };
    let (position, height) = ([number(30)?, number(34)?], number(38)?);
    let content = record.get(60..)?.strip_suffix(&[0])?;
    if height <= 0.0
        || content.is_empty()
        || content.starts_with(b"|")
        || content
            .iter()
            .any(|byte| matches!(byte, 0..=9 | 11 | 12 | 14..=31 | 127..=159))
    {
        return None;
    }
    // Multi-line texts break lines with CR LF.
    let text: String = content
        .iter()
        .copied()
        .filter(|&byte| byte != b'\r')
        .map(char::from)
        .collect();
    let text = text.trim_end_matches('\n').to_string();
    (!text.trim().is_empty()).then_some((position, height, text, angle))
}

/// An embedded bitmap: its rectangle `[x1, y1, x2, y2]` (bytes 34..50) and the
/// BMP file stored after its file names.
pub fn bitmap_entity(tag: u32, record: &[u8]) -> Option<([f32; 4], &[u8])> {
    if tag & 0x00ff_ffff != 4 || record.len() < IMAGE_PREFIX + 26 {
        return None;
    }
    let rect: [f32; 4] = std::array::from_fn(|index| {
        let at = 34 + index * 4;
        f32::from_le_bytes(record[at..at + 4].try_into().unwrap())
    });
    if !rect.iter().all(|value| value.is_finite()) || rect[0] >= rect[2] || rect[1] >= rect[3] {
        return None;
    }
    let start = (60..record.len().min(1024)).find(|&at| {
        record[at..].starts_with(b"BM")
            && record.get(at + 2..at + 6).is_some_and(|size| {
                u32::from_le_bytes(size.try_into().unwrap()) as usize == record.len() - at
            })
    })?;
    Some((rect, &record[start..]))
}

/// A clickable area (tag 10) in exercise drawings: its rectangle (x1, y1, x2, y2)
/// and the command it runs, e.g. `LOADM;#Symbol\Ovning\...\hus2.FCW;`.
pub fn link_entity(tag: u32, record: &[u8]) -> Option<([f32; 4], String)> {
    if tag & 0x00ff_ffff != 10 || record.len() < 78 {
        return None;
    }
    let value = |at: usize| f32::from_le_bytes(record[at..at + 4].try_into().unwrap());
    let [x1, y1, x2, y2] = [value(28), value(32), value(36), value(40)];
    if ![x1, y1, x2, y2].iter().all(|value| value.is_finite()) {
        return None;
    }
    let text = &record[76..];
    let end = text
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(text.len());
    let command: String = text[..end].iter().copied().map(char::from).collect();
    let command = command.trim().to_string();
    (!command.is_empty()).then_some(([x1.min(x2), y1.min(y2), x1.max(x2), y1.max(y2)], command))
}

/// Width of a text in character cells: its longest line.
pub fn text_columns(text: &str) -> usize {
    text.lines()
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(0)
}

/// Whether a text record is centred on its insertion point (byte 58 = 1)
/// rather than left-aligned (0).
pub fn text_centered(record: &[u8]) -> bool {
    record.get(58) == Some(&1)
}

/// Walks every entity record from `start`, stepping over the five-byte
/// `05 00 00 00 <flag>` markers that separate nested symbol blocks.
pub fn walk_entities(payload: &[u8], start: usize) -> impl Iterator<Item = (usize, u32, &[u8])> {
    walk_with_markers(payload, start).filter(|(_, tag, _)| *tag != MARKER)
}

/// Tag reported by [`walk_with_markers`] for a `05 00 00 00 <flag>` marker; the
/// record is the flag byte (0 opens a nested group, 1 closes it).
pub const MARKER: u32 = u32::MAX;

/// Like [`walk_entities`], but also yields the group markers.
pub fn walk_with_markers(
    payload: &[u8],
    start: usize,
) -> impl Iterator<Item = (usize, u32, &[u8])> {
    let mut offset = start;
    std::iter::from_fn(move || {
        let remaining = payload.get(offset..)?;
        if remaining.starts_with(&[5, 0, 0, 0]) && remaining.len() >= 5 {
            let position = offset;
            offset += 5;
            return Some((position, MARKER, &remaining[4..5]));
        }
        let length = u32::from_le_bytes(remaining.get(..4)?.try_into().ok()?) as usize;
        if length < 8 {
            return None;
        }
        let record = remaining.get(..length)?;
        let tag = u32::from_le_bytes(record[4..8].try_into().ok()?);
        let position = offset;
        offset += length;
        Some((position, tag, record))
    })
}

/// A `0x11` record starts a filled group: the entities up to its closing marker
/// bound a solid area (EasyEL's "Fyllda" outlets).
pub fn is_fill_group(tag: u32, record: &[u8]) -> bool {
    tag & 0x00ff_ffff == 0x11 && record.len() == 30
}

/// Joins loose segments end to end into one closed outline, if they form one.
pub fn chain_outline(segments: &[[f32; 4]]) -> Option<Vec<[f32; 2]>> {
    chain_outline_within(segments, 0.02)
}

/// As `chain_outline`, with ends counted as meeting within `fraction` of the
/// longest segment (small for outlines with many short arc pieces).
pub fn chain_outline_within(segments: &[[f32; 4]], fraction: f32) -> Option<Vec<[f32; 2]>> {
    let mut left: Vec<[f32; 4]> = segments.to_vec();
    let first = left.first().copied()?;
    left.remove(0);
    let mut outline = vec![[first[0], first[1]], [first[2], first[3]]];
    let size = segments
        .iter()
        .map(|[x1, y1, x2, y2]| (x2 - x1).abs().max((y2 - y1).abs()))
        .fold(0.0_f32, f32::max);
    let near =
        |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() <= size * fraction + 1e-3;
    while !left.is_empty() {
        let end = *outline.last()?;
        let index = left
            .iter()
            .position(|&[x1, y1, x2, y2]| near([x1, y1], end) || near([x2, y2], end))?;
        let [x1, y1, x2, y2] = left.remove(index);
        outline.push(if near([x1, y1], end) {
            [x2, y2]
        } else {
            [x1, y1]
        });
    }
    if outline.len() < 4 || !near(outline[0], *outline.last()?) {
        return None;
    }
    // Drop the closing point and any repeated points: zero-length edges upset fills.
    outline.pop();
    outline.dedup_by(|a, b| (a[0] - b[0]).abs() + (a[1] - b[1]).abs() < 1e-3);
    (outline.len() >= 3).then_some(outline)
}

/// The name stored in a 96-byte symbol block header (`Flik~Etikett` in icon menus).
pub fn symbol_header_name(tag: u32, record: &[u8]) -> Option<String> {
    if !is_symbol_header(tag, record) {
        return None;
    }
    let name = record[32..].split(|byte| *byte == 0).next()?;
    Some(name.iter().copied().map(char::from).collect())
}

/// An EasyEL command attached to an icon-menu entry, such as
/// `ELINSERT;#Symbol\Byggel\Uttag\UttagN.FCW;3;` or `imenu #ikoner\…\Mi_uttag.fcw;`.
pub fn command_text(tag: u32, record: &[u8]) -> Option<String> {
    if tag & 0x00ff_ffff != 5 {
        return None;
    }
    let lower: Vec<u8> = record.iter().map(u8::to_ascii_lowercase).collect();
    let start = [b"elinsert".as_slice(), b"imenu", b"elmenu"]
        .iter()
        .filter_map(|word| lower.windows(word.len()).position(|window| window == *word))
        .min();
    let Some(start) = start else {
        // Any other command is the text itself, starting with `|` (e.g. `|lysror;`).
        let content = record.get(60..)?.split(|byte| *byte == 0).next()?;
        return (content.starts_with(b"|") && content.len() > 2).then(|| content.iter().copied().map(char::from).collect());
    };
    let text = record[start..].split(|byte| *byte == 0).next()?;
    Some(text.iter().copied().map(char::from).collect())
}

/// The layer an entity record is on (bytes 12..14).
pub fn entity_layer(record: &[u8]) -> u16 {
    record.get(12..14).map_or(0, |bytes| u16::from_le_bytes([bytes[0], bytes[1]]))
}

/// The drawing's layer table (record 0x300): number and name of every layer.
/// EasyEL's sheets are layers named like `01 Belysning`.
pub fn layer_names(payload: &[u8]) -> Vec<(u16, String)> {
    let Some((_, _, record)) = records_at(payload, 0x100).find(|(_, tag, _)| *tag == 0x300) else {
        return Vec::new();
    };
    let mut names = Vec::new();
    let mut offset = 16;
    while let Some(entry) = record.get(offset..offset + 4) {
        let length = u32::from_le_bytes(entry.try_into().unwrap()) as usize;
        let Some(entry) = record.get(offset..offset + length).filter(|_| length >= 11) else {
            break;
        };
        let number = u16::from_le_bytes([entry[4], entry[5]]);
        let name: String = entry[10..].split(|byte| *byte == 0).next().unwrap_or_default().iter().copied().map(char::from).collect();
        names.push((number, name));
        offset += length;
    }
    names
}

/// A layer table with MERGE, STANDARD and the given layers; `current` is the active one.
/// Byte of the payload header that makes EasyEL draw on white (0x0f in the installation
/// drawings, 0 in the black circuit diagrams and symbols).
const WHITE_FLAGS_BYTE: usize = 28;
const WHITE_FLAGS: u8 = 0x0f;
/// Byte of the 0x1000 settings record with the paper colour (7 white) beside that flag.
const BACKGROUND_BYTE: usize = 18;
/// Bytes of the 0x200 record holding the view: width, height, centre x, centre y.
const VIEW_BYTES: std::ops::Range<usize> = 58..74;

/// Whether an FCW drawing has a white drawing area; None for a payload too short to say.
pub fn white_background(payload: &[u8]) -> Option<bool> {
    payload.get(WHITE_FLAGS_BYTE).map(|&flags| flags != 0)
}

/// Points the drawing's view (0x200) and the views that match it (0x800) at `bounds`
/// (min x, min y, _, max x, max y, _) with a margin, so the drawing opens in sight.
fn set_view(payload: &mut [u8], bounds: [f32; 6]) {
    let [x1, y1, _, x2, y2, _] = bounds;
    if ![x1, y1, x2, y2].iter().all(|value| value.is_finite()) {
        return;
    }
    let width = ((x2 - x1) * 1.1).max(10.0);
    let height = ((y2 - y1) * 1.1).max(10.0);
    let mut view = Vec::new();
    for value in [width, height, (x1 + x2) / 2.0, (y1 + y2) / 2.0] {
        view.extend_from_slice(&value.to_le_bytes());
    }
    let Some(info) = records_at(payload, 0x100)
        .find(|(_, tag, record)| *tag == 0x200 && record.len() >= VIEW_BYTES.end)
        .map(|(offset, _, _)| offset)
    else {
        return;
    };
    let old = payload[info + VIEW_BYTES.start..info + VIEW_BYTES.end].to_vec();
    payload[info + VIEW_BYTES.start..info + VIEW_BYTES.end].copy_from_slice(&view);
    let views = records_at(payload, 0x100)
        .find(|(_, tag, _)| *tag == 0x800)
        .map(|(offset, _, record)| offset..offset + record.len());
    if let Some(range) = views {
        let record = &mut payload[range];
        let mut at = 0;
        while let Some(found) = record[at..].windows(old.len()).position(|window| window == old) {
            let start = at + found;
            record[start..start + old.len()].copy_from_slice(&view);
            at = start + old.len();
        }
    }
}

fn layer_table(layers: &[(u16, String)], current: u16) -> io::Result<Vec<u8>> {
    let mut entries = Vec::new();
    let all = [(0, "MERGE".to_string()), (1, "STANDARD".to_string())];
    for (number, name) in all.iter().chain(layers) {
        let mut bytes: Vec<u8> = name
            .chars()
            .map(|c| if (c as u32) < 0x100 { c as u8 } else { b'?' })
            .collect();
        bytes.push(0);
        let length = u32::try_from(10 + bytes.len()).map_err(io::Error::other)?;
        entries.extend_from_slice(&length.to_le_bytes());
        entries.extend_from_slice(&number.to_le_bytes());
        // Flags as EasyEL sets them: MERGE and STANDARD 0x80, the frame layer RAM 0x82.
        let flags = match name.as_str() {
            "MERGE" | "STANDARD" => 0x80,
            "RAM" => 0x82,
            "Info (hidden)" => 0x81,
            _ => 0,
        };
        entries.extend_from_slice(&[flags, 0, 0xff, 0xff]);
        entries.extend_from_slice(&bytes);
    }
    let next = layers.iter().map(|(number, _)| *number + 1).max().unwrap_or(0x100).max(0x100);
    let length = u32::try_from(16 + entries.len() + 4).map_err(io::Error::other)?;
    let mut record = Vec::new();
    record.extend_from_slice(&length.to_le_bytes());
    record.extend_from_slice(&0x300_u32.to_le_bytes());
    record.extend_from_slice(&length.to_le_bytes());
    record.extend_from_slice(&current.to_le_bytes());
    record.extend_from_slice(&next.to_le_bytes());
    record.extend_from_slice(&entries);
    record.extend_from_slice(&[0; 4]);
    Ok(record)
}

/// One object to write into an FCW drawing (FCW coordinates, y up).
#[derive(Clone, Debug, PartialEq)]
pub enum Entity {
    Line([f32; 4]),
    Circle([f32; 2], f32),
    /// Baseline start, height and text (lines separated by `\n`).
    /// Insertion point, height, text and rotation (radians, counter-clockwise).
    Text([f32; 2], f32, String, f32),
    /// A clickable button (x1, y1, x2, y2) running an EasyEL command such as
    /// `|loadm;#Demo.fcw;`; EasyEL draws the button, its caption is a text.
    Link([f32; 4], String),
    /// A closed outline, filled (EasyEL's solid fill style) or not.
    Polygon(Vec<[f32; 2]>, bool),
    /// A picture (x1, y1, x2, y2) stored as a Windows BMP file.
    Image([f32; 4], Vec<u8>),
    /// Opens an EasyEL sheet (`S:` in its status bar) named like `01 Belysning`,
    /// holding the objects up to the next `SheetEnd`; the active one is shown when
    /// the drawing opens.
    Sheet(String, bool),
    /// Closes the sheet opened last.
    SheetEnd,
}

/// Windows-1252 as EasyEL reads it, lines ending with CR LF; no terminating zero.
fn cp1252(text: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for c in text.chars() {
        match c {
            '\n' => bytes.extend_from_slice(b"\r\n"),
            '\r' => {}
            c if (c as u32) < 0x100 && !(0x80..0xa0).contains(&(c as u32)) => bytes.push(c as u8),
            _ => bytes.push(b'?'),
        }
    }
    bytes
}

/// The name of an EasyEL sheet record (tag 0x29), such as `01 Belysning`.
pub fn sheet_name(record: &[u8]) -> String {
    let name = record.get(32..).unwrap_or_default();
    let end = name.iter().position(|&byte| byte == 0).unwrap_or(name.len());
    name[..end].iter().copied().map(char::from).collect()
}

/// EasyEL's own data on its hidden information layer: records of kind 4 with flags
/// (tags such as 0x804, 0x8804, 0x9004) holding the drawing's field table, symbol
/// types with their next designation and the title block fields. Kept whole, so an
/// exported drawing gives them back to EasyEL unchanged.
pub fn info_records(payload: &[u8]) -> Vec<Vec<u8>> {
    walk_entities(payload, 0x100)
        .filter(|(_, tag, record)| tag & 0xff == 4 && tag & 0xff00 != 0 && record.len() >= 28 && entity_layer(record) == INFO_LAYER)
        .map(|(_, _, record)| record.to_vec())
        .collect()
}

/// The named fields of an information record (`Benämning` = `FO0`, `Ampere` = `10A`,
/// `Projektnummer` …), each after the symbol type it belongs to (`Säkerhetsbrytare`).
/// Entries are length, id, type, flags, name and value; short ones (terminal names
/// such as `U1`) carry only a name and are left out.
pub fn info_fields(record: &[u8]) -> Vec<(String, String)> {
    let text = |bytes: &[u8]| -> String { bytes.iter().copied().map(char::from).collect() };
    let cstr = |at: usize| -> Option<&[u8]> {
        let rest = record.get(at..)?;
        Some(&rest[..rest.iter().position(|&byte| byte == 0)?])
    };
    let mut fields = Vec::new();
    // The entries follow a fixed 51-byte head.
    let mut at = 51;
    while let Some(length) = record.get(at..at + 2).map(|bytes| usize::from(u16::from_le_bytes([bytes[0], bytes[1]]))) {
        // Two zero bytes end a section (the terminal names come first).
        if length == 0 {
            at += 2;
            continue;
        }
        if length < 5 || at + length > record.len() {
            break;
        }
        let short = cstr(at + 4).is_some_and(|name| 4 + name.len() + 1 == length);
        if !short {
            if let Some(name) = cstr(at + 7).filter(|name| !name.is_empty()) {
                let value = cstr(at + 7 + name.len() + 1).unwrap_or_default();
                fields.push((text(name), text(value)));
            }
        }
        at += length;
    }
    fields
}

/// EasyEL's sheet groups: the payload range each sheet record's group covers and the
/// sheet's name. Groups nest (the shown sheet encloses the others), so the innermost
/// range holding an object names its sheet.
pub fn sheet_groups(payload: &[u8]) -> Vec<(std::ops::Range<usize>, String)> {
    let mut groups = Vec::new();
    let mut pending: Option<String> = None;
    let mut open: Vec<Option<(usize, String)>> = Vec::new();
    for (offset, tag, record) in walk_with_markers(payload, 0x100) {
        if tag == MARKER {
            if record.first() == Some(&0) {
                open.push(pending.take().map(|name| (offset, name)));
            } else if let Some(Some((start, name))) = open.pop() {
                groups.push((start..offset, name));
            }
            continue;
        }
        pending = (tag & 0x00ff_ffff == 0x29 && record.len() >= 96).then(|| sheet_name(record)).filter(|name| !name.is_empty());
    }
    groups
}

/// The sheet whose group holds the object at `offset`, from `sheet_groups`.
pub fn sheet_at(groups: &[(std::ops::Range<usize>, String)], offset: usize) -> Option<&str> {
    groups
        .iter()
        .filter(|(range, _)| range.contains(&offset))
        .min_by_key(|(range, _)| range.len())
        .map(|(_, name)| name.as_str())
}

/// The sheet EasyEL shows when the drawing opens (state byte 3), if it names one.
pub fn active_sheet(payload: &[u8]) -> Option<String> {
    walk_entities(payload, 0x100)
        .find(|(_, tag, record)| tag & 0x00ff_ffff == 0x29 && record.len() >= 96 && record[28] == 3)
        .map(|(_, _, record)| sheet_name(record))
        .filter(|name| !name.is_empty())
}

/// Bytes 58..76 of a link record, as in every EasyEL drawing.
const LINK_TAIL: [u8; 18] = [0, 0, 0x80, 0x3f, 0, 0, 0, 0, 0, 0, 0x16, 0x43, 0, 0x80, 0, 0, 0x10, 0];
/// Where a picture's BMP file starts in its record.
const IMAGE_PREFIX: usize = 314;
/// EasyEL's hidden information layer, which carries each sheet's companion record.
pub const INFO_LAYER: u16 = 0x117;

/// An entity with its FastCAD colour number.
#[derive(Clone, Debug, PartialEq)]
pub struct Colored {
    pub entity: Entity,
    pub color: u8,
    /// The layer number; 1 is STANDARD.
    pub layer: u16,
    /// Linjebredd (CHANGELW) in drawing units, bytes 20–23 of the header; 0 is thin.
    pub width: f32,
}

/// An object's line width (bytes 20–23 of its header), when it has one.
pub fn line_width(record: &[u8]) -> Option<f32> {
    let width = f32::from_le_bytes(record.get(20..24)?.try_into().ok()?);
    (width.is_finite() && width > 0.0 && width < 1000.0).then_some(width)
}

pub fn write_line_fixture(template: &[u8], lines: &[[f32; 4]]) -> io::Result<Vec<u8>> {
    let entities: Vec<Colored> = lines
        .iter()
        .map(|&line| Colored { entity: Entity::Line(line), color: 1, layer: 1, width: 0.0 })
        .collect();
    write_entities(template, &entities, &[], None, &[])
}

/// The 28 bytes every entity record starts with: length, tag (kind and colour),
/// pen colour, layer 1 shown, and the running id.
fn record_header(kind: u32, length: usize, color: u8, layer: u16, id: usize) -> io::Result<Vec<u8>> {
    let mut record = vec![0; 28];
    let length = u32::try_from(length).map_err(io::Error::other)?;
    record[..4].copy_from_slice(&length.to_le_bytes());
    record[4..8].copy_from_slice(&(kind | u32::from(color) << 24).to_le_bytes());
    record[8] = color;
    record[12..14].copy_from_slice(&layer.to_le_bytes());
    let id = u32::try_from(id).map_err(io::Error::other)?;
    record[24..28].copy_from_slice(&id.to_le_bytes());
    Ok(record)
}

/// Writes lines, circles and texts into an empty EasyEL sheet, with the extra
/// layers (`01 Belysning` …) they are on.
/// Writes `entities` after the header tables of the empty `template`. `layers` replace
/// the template's layer table when given; `white_background` gives the drawing a white
/// drawing area like EasyEL's installation drawings (false black, None the template's).
/// The view is set to show everything written. `info` are EasyEL's own records from
/// `info_records`, written back unchanged after the objects; the objects' ids follow
/// theirs.
pub fn write_entities(
    template: &[u8],
    entities: &[Colored],
    layers: &[(u16, String)],
    white_background: Option<bool>,
    info: &[Vec<u8>],
) -> io::Result<Vec<u8>> {
    let mut payload = decode_payload(template)?;
    if !layers.is_empty() {
        let Some((offset, _, record)) = records_at(&payload, 0x100).find(|(_, tag, _)| *tag == 0x300) else {
            return Err(io::Error::other("The FCW template has no layer table"));
        };
        let end = offset + record.len();
        // STANDARD stays current, as in EasyEL's own drawings.
        payload.splice(offset..end, layer_table(layers, 1)?);
    }
    let last = records_at(&payload, 0x100).last();
    let finite = |values: &[f32]| values.iter().all(|value| value.is_finite());
    if !matches!(last, Some((offset, 0x1100, record)) if offset + record.len() == payload.len())
        || entity_start(&payload).is_some()
        || entities.is_empty()
        || !entities.iter().all(|colored| match &colored.entity {
            Entity::Line(line) => finite(line),
            Entity::Circle(centre, radius) => finite(centre) && radius.is_finite() && *radius > 0.0,
            Entity::Text(at, height, _, _) => finite(at) && height.is_finite() && *height > 0.0,
            Entity::Link(rect, _) => finite(rect),
            Entity::Polygon(points, _) => points.len() >= 3 && points.iter().all(|point| finite(point)),
            Entity::Image(rect, bmp) => finite(rect) && bmp.starts_with(b"BM"),
            Entity::Sheet(name, _) => !name.is_empty(),
            Entity::SheetEnd => true,
        })
    {
        return Err(io::Error::other(
            "Expected an empty FCW template and finite coordinates",
        ));
    }
    let mut bounds = [f32::INFINITY, f32::INFINITY, 0.0, f32::NEG_INFINITY, f32::NEG_INFINITY, 0.0];
    let mut grow = |x: f32, y: f32| {
        bounds[0] = bounds[0].min(x);
        bounds[1] = bounds[1].min(y);
        bounds[3] = bounds[3].max(x);
        bounds[4] = bounds[4].max(y);
    };
    let first_id = info
        .iter()
        .filter_map(|record| record.get(24..28))
        .map(|bytes| u32::from_le_bytes(bytes.try_into().unwrap()) as usize)
        .max()
        .unwrap_or(0);
    for (index, colored) in entities.iter().enumerate() {
        let id = first_id + index + 1;
        let record = match &colored.entity {
            Entity::Line([x1, y1, x2, y2]) => {
                grow(*x1, *y1);
                grow(*x2, *y2);
                let mut record = record_header(2, 44, colored.color, colored.layer, id)?;
                record[20..24].copy_from_slice(&colored.width.to_le_bytes());
                for value in [x1, y1, x2, y2] {
                    record.extend_from_slice(&value.to_le_bytes());
                }
                record
            }
            Entity::Circle([x, y], radius) => {
                grow(x - radius, y - radius);
                grow(x + radius, y + radius);
                let mut record = record_header(6, 40, colored.color, colored.layer, id)?;
                record[20..24].copy_from_slice(&colored.width.to_le_bytes());
                for value in [x, y, radius] {
                    record.extend_from_slice(&value.to_le_bytes());
                }
                record
            }
            Entity::Text([x, y], height, text, angle) => {
                let mut bytes = cp1252(text);
                bytes.push(0);
                let lines = text.lines().count().max(1) as f32;
                let columns = text_columns(text) as f32;
                grow(*x, *y - height * (lines - 1.0) * 1.5);
                grow(x + height * 0.6 * columns, y + height);
                let mut record = record_header(5, 60 + bytes.len(), colored.color, colored.layer, id)?;
                record.extend_from_slice(&[0, 0]);
                for value in [x, y, height, &1.0, angle] {
                    record.extend_from_slice(&value.to_le_bytes());
                }
                record.extend_from_slice(&[0; 10]);
                record.extend_from_slice(&bytes);
                record
            }
            Entity::Link(rect, command) => {
                let [x1, y1, x2, y2] = [rect[0].min(rect[2]), rect[1].min(rect[3]), rect[0].max(rect[2]), rect[1].max(rect[3])];
                grow(x1, y1);
                grow(x2, y2);
                let mut bytes = cp1252(command);
                bytes.push(0);
                let mut record = record_header(10, 76 + bytes.len(), colored.color, colored.layer, id)?;
                record[18] = 1;
                for value in [x1, y1, x2, y2] {
                    record.extend_from_slice(&value.to_le_bytes());
                }
                record.extend_from_slice(&[0, 0]);
                // The first corner again, then the caption height EasyEL uses.
                for value in [x1, y1, (y2 - y1) * 0.3] {
                    record.extend_from_slice(&value.to_le_bytes());
                }
                record.extend_from_slice(&LINK_TAIL);
                record.extend_from_slice(&bytes);
                record
            }
            Entity::Polygon(points, filled) => {
                for &[x, y] in points {
                    grow(x, y);
                }
                let mut record = record_header(3, 42 + points.len() * 8, colored.color, colored.layer, id)?;
                record[18] = u8::from(*filled);
                record[20..24].copy_from_slice(&colored.width.to_le_bytes());
                record.extend_from_slice(&[0, 8, 0, 0, 0, 0]);
                let count = u16::try_from(points.len()).map_err(io::Error::other)?;
                record.extend_from_slice(&f32::from(count).to_le_bytes());
                record.extend_from_slice(&count.to_le_bytes());
                record.extend_from_slice(&[0x80, 0]);
                for [x, y] in points {
                    record.extend_from_slice(&x.to_le_bytes());
                    record.extend_from_slice(&y.to_le_bytes());
                }
                record
            }
            Entity::Image(rect, bmp) => {
                let [x1, y1, x2, y2] = [rect[0].min(rect[2]), rect[1].min(rect[3]), rect[0].max(rect[2]), rect[1].max(rect[3])];
                grow(x1, y1);
                grow(x2, y2);
                let mut record = record_header(4, IMAGE_PREFIX + bmp.len(), colored.color, colored.layer, id)?;
                record[16] = 7;
                record[18] = 1;
                record.extend_from_slice(&[0x20, 0, 0x21, 0, 0, 0x40]);
                for value in [x1, y1, x2, y2] {
                    record.extend_from_slice(&value.to_le_bytes());
                }
                record.resize(58, 0);
                record.extend_from_slice(format!("$bild{id}.bmp").as_bytes());
                record.resize(IMAGE_PREFIX, 0);
                record.extend_from_slice(bmp);
                record
            }
            Entity::Sheet(name, active) => {
                // The sheet group's header (96 bytes, no id), the marker opening the
                // group, and the companion record on the hidden layer.
                let mut record = record_header(0x29, 96, 1, 1, 0)?;
                record.extend_from_slice(if *active { &[3, 0xa0, 2, 0xa0] } else { &[0, 0x20, 0, 0x20] });
                let mut bytes = cp1252(name);
                bytes.truncate(63);
                record.extend_from_slice(&bytes);
                record.resize(96, 0);
                record.extend_from_slice(&[5, 0, 0, 0, 0]);
                record.extend_from_slice(&record_header(1, 36, 1, INFO_LAYER, id)?);
                record.resize(96 + 5 + 36, 0);
                record
            }
            Entity::SheetEnd => vec![5, 0, 0, 0, 1],
        };
        payload.extend_from_slice(&record);
    }
    for record in info {
        if record.len() >= 28 && u32::from_le_bytes(record[..4].try_into().unwrap()) as usize == record.len() {
            payload.extend_from_slice(record);
        }
    }
    for (field, value) in payload[32..56].chunks_exact_mut(4).zip(bounds) {
        field.copy_from_slice(&value.to_le_bytes());
    }
    set_view(&mut payload, bounds);
    if let Some(white) = white_background {
        // EasyEL's own drawings set both: the header flags and the settings colour.
        payload[WHITE_FLAGS_BYTE] = if white { WHITE_FLAGS } else { 0 };
        let settings = records_at(&payload, 0x100)
            .find(|(_, tag, record)| *tag == 0x1000 && record.len() > BACKGROUND_BYTE)
            .map(|(offset, _, _)| offset);
        if let Some(offset) = settings {
            payload[offset + BACKGROUND_BYTE] = if white { 7 } else { 0 };
        }
    }
    let mut result = template[..HEADER_BYTES].to_vec();
    result.extend_from_slice(&payload);
    Ok(result)
}

pub fn decode_payload(file: &[u8]) -> io::Result<Vec<u8>> {
    let stream = file
        .get(HEADER_BYTES..)
        .filter(|_| file.starts_with(b"FCW (FastCAD for Windows) "))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Unknown FCW container"))?;
    if stream.starts_with(&[0, 1, 0, 0, 0, 0, 0, 0])
        && (16..=MAX_PAYLOAD_BYTES).contains(&stream.len())
        && stream.get(12..14) == Some(&[4, 24])
    {
        return Ok(stream.to_vec());
    }
    if !stream.starts_with(&[0, 5]) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Unknown FCW payload",
        ));
    }
    let reader = explode::ExplodeReader::new(stream);
    let mut payload = Vec::new();
    reader
        .take(MAX_PAYLOAD_BYTES as u64 + 1)
        .read_to_end(&mut payload)?;
    if payload.len() > MAX_PAYLOAD_BYTES {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "FCW payload exceeds 32 MiB",
        ));
    }
    Ok(payload)
}
