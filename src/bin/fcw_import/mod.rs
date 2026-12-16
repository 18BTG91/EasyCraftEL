use super::{Mark, Tool, fcw};
use std::io;

pub fn import(file: &[u8]) -> io::Result<(Vec<Mark>, usize)> {
    let payload = fcw::decode_payload(file)?;
    if let Some(group) = fcw::leading_geometry(&payload) {
        if let Ok(result) = read_group(&payload, group, true) {
            return Ok(result);
        }
    }
    let group = fcw::entity_groups(&payload).next().ok_or_else(|| {
        io::Error::other("Ritningen har en FCW-objektstruktur som ännu inte stöds.")
    })?;
    read_group(&payload, group, true)
}

/// A whole drawing: the geometry of every group and nested group in the file, such
/// as an exercise's frame (group `A`) and its content (group `1`).
/// Whether an EasyEL name is a sheet label such as `01 Belysning` (floor, sheet).
fn is_sheet_label(name: &str) -> bool {
    matches!(name.split_once(' '), Some((floor, rest)) if floor.len() == 2 && floor.chars().all(|c| c.is_ascii_digit()) && !rest.trim().is_empty())
}

pub fn import_drawing(file: &[u8]) -> io::Result<(Vec<Mark>, usize)> {
    let payload = fcw::decode_payload(file)?;
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut current: Option<(usize, usize)> = None;
    for (offset, tag, record) in fcw::walk_with_markers(&payload, 0x100) {
        if tag == fcw::MARKER {
            runs.extend(current.take());
        } else {
            let end = offset + record.len();
            current = Some(current.map_or((offset, end), |(start, _)| (start, end)));
        }
    }
    runs.extend(current);
    let mut marks = Vec::new();
    let mut skipped = 0;
    let mut fill_pending = None;
    for (start, end) in runs {
        let range = fcw::EntityGroup {
            start,
            end,
            separator: None,
        };
        // A run ending in a filled group's 0x11 record: its outline is the next run.
        let filled = fill_pending.take();
        fill_pending = fcw::records_at(&payload[..end], start)
            .last()
            .filter(|(_, tag, record)| fcw::is_fill_group(*tag, record))
            .map(|(offset, tag, record)| (fcw::entity_layer(record), (tag >> 24) as u8, offset));
        if let Ok((more, more_skipped)) = read_group_filled(&payload, range, true, filled) {
            marks.extend(more);
            skipped += more_skipped;
        }
    }
    if marks.is_empty() {
        return import(file);
    }
    Ok((marks, skipped))
}

#[derive(Clone)]
pub struct SymbolVariant {
    pub number: usize,
    pub segments: Vec<[[f32; 2]; 2]>,
    pub labels: Vec<super::SymbolLabel>,
    /// Solid areas: closed outlines in the same symbol-local units as `segments`.
    pub fills: Vec<Vec<[f32; 2]>>,
    /// Symbol layer (decides the sheets it belongs on), when the file names one.
    pub layer: Option<u16>,
    pub skipped: usize,
    pub name: Option<String>,
}

impl SymbolVariant {
    pub fn label(&self) -> String {
        if self.number == 0 {
            "Grundgeometri".into()
        } else {
            match &self.name {
                Some(name) => format!("Variant {} · {name}", self.number),
                None => format!("Variant {}", self.number),
            }
        }
    }
}

/// Drawing units per FCW symbol unit: EasyEL's outlet half circle (radius ≈ 122.6)
/// becomes about 40 units wide, the size symbols have always had on the canvas.
pub const SYMBOL_SCALE: f32 = 1.0 / 6.0;

type Geometry = (Vec<[[f32; 2]; 2]>, Vec<super::SymbolLabel>);

/// A group's marks as symbol-local segments and labels: FCW origin at (0, 0), y down.
fn group_geometry(marks: Vec<Mark>) -> Geometry {
    let k = SYMBOL_SCALE;
    let at = |[x, y]: [f32; 2]| [x * k, y * k];
    let mut segments = Vec::new();
    let mut labels = Vec::new();
    for mark in marks {
        match mark.tool {
            // Symbol labels stay upright; a turned text in a symbol is left out.
            Tool::Text if mark.angle != 0.0 => {}
            Tool::Text => labels.push(super::SymbolLabel {
                start: at(mark.start),
                end: at(mark.end),
                text: mark.text,
            }),
            Tool::Circle => {
                let centre = mark.start;
                let radius = (mark.end[0] - centre[0]).hypot(mark.end[1] - centre[1]);
                let point = |index: usize| {
                    let angle = std::f32::consts::TAU * index as f32 / 48.0;
                    at([
                        centre[0] + radius * angle.cos(),
                        centre[1] + radius * angle.sin(),
                    ])
                };
                segments.extend((0..48).map(|index| [point(index), point(index + 1)]));
            }
            Tool::Path => {
                let [ax, ay] = mark.start;
                segments.extend(
                    mark.segments.iter().map(|&[[x1, y1], [x2, y2]]| {
                        [at([ax + x1, ay + y1]), at([ax + x2, ay + y2])]
                    }),
                );
            }
            _ => segments.push([at(mark.start), at(mark.end)]),
        }
    }
    (segments, labels)
}

/// The first symbol layer number recorded in `start..end`.
fn range_layer(payload: &[u8], start: usize, end: usize) -> Option<u16> {
    fcw::walk_with_markers(&payload[..end], start)
        .find_map(|(_, tag, record)| fcw::symbol_layer(tag, record))
        .map(|(layer, _)| layer)
}

/// Closed outlines of the filled (`0x11`) groups inside `start..end`, symbol-local.
fn group_fills(payload: &[u8], start: usize, end: usize) -> Vec<Vec<[f32; 2]>> {
    let k = SYMBOL_SCALE;
    let mut fills = Vec::new();
    let mut fill: Option<(usize, Vec<[f32; 4]>)> = None;
    let mut pending = false;
    for (_, tag, record) in fcw::walk_with_markers(&payload[..end], start) {
        if tag == fcw::MARKER {
            let opens = record == [0];
            if let Some((depth, segments)) = &mut fill {
                if opens {
                    *depth += 1;
                } else {
                    *depth -= 1;
                    if *depth == 0 {
                        fills.extend(fcw::chain_outline(segments));
                        fill = None;
                    }
                }
            } else if pending && opens {
                fill = Some((1, Vec::new()));
                pending = false;
            }
        } else if fcw::is_fill_group(tag, record) {
            pending = true;
        } else if let Some(polygon) = fcw::filled_polygon(tag, record) {
            fills.push(polygon);
        } else if let Some((_, segments)) = &mut fill {
            segments.extend(super::icon_menu::record_segments(tag, record).unwrap_or_default());
        }
    }
    fills
        .into_iter()
        .map(|outline| outline.into_iter().map(|[x, y]| [x * k, -y * k]).collect())
        .collect()
}

/// The symbol's variants as EasyEL inserts them (`elinsert …;N;`): the leading base
/// geometry (variant 0) plus, for N ≥ 1, the N-th marked group drawn on top of it,
/// all around the symbol's own origin.
pub fn symbol_variants(file: &[u8]) -> io::Result<Vec<SymbolVariant>> {
    let payload = fcw::decode_payload(file)?;
    // Base: the leading geometry plus loose top-level geometry between and after the
    // variant groups; every variant draws it.
    let base_ranges: Vec<(usize, usize)> = match fcw::leading_geometry(&payload) {
        Some(group) => std::iter::once((group.start, group.end))
            .chain(fcw::loose_ranges(&payload))
            .collect(),
        None => Vec::new(),
    };
    let mut base_fills = Vec::new();
    let base_layer = base_ranges
        .iter()
        .find_map(|&(start, end)| range_layer(&payload, start, end));
    let mut base_geometry: Option<(Geometry, usize)> = None;
    for &(start, end) in &base_ranges {
        base_fills.extend(group_fills(&payload, start, end));
        let range = fcw::EntityGroup {
            start,
            end,
            separator: None,
        };
        if let Ok((marks, skipped)) = read_group(&payload, range, true) {
            let ((segments, labels), total) = base_geometry.get_or_insert_with(Default::default);
            let (more_segments, more_labels) = group_geometry(marks);
            segments.extend(more_segments);
            labels.extend(more_labels);
            *total += skipped;
        }
    }
    let base = base_geometry;
    let mut variants = Vec::new();
    if let Some(((segments, labels), skipped)) = &base {
        variants.push(SymbolVariant {
            number: 0,
            segments: segments.clone(),
            labels: labels.clone(),
            fills: base_fills.clone(),
            layer: base_layer,
            skipped: *skipped,
            name: None,
        });
    }
    for (index, group) in fcw::entity_groups(&payload).enumerate() {
        let name = fcw::group_name(&payload, &group);
        let layer = range_layer(&payload, group.start, group.end).or(base_layer);
        let mut fills = base_fills.clone();
        fills.extend(group_fills(&payload, group.start, group.end));
        let own = read_group(&payload, group, true).ok();
        if own.is_none() && base.is_none() {
            continue;
        }
        let (mut segments, mut labels, mut skipped) = match &base {
            Some(((segments, labels), skipped)) => (segments.clone(), labels.clone(), *skipped),
            None => (Vec::new(), Vec::new(), 0),
        };
        if let Some((marks, own_skipped)) = own {
            let (own_segments, own_labels) = group_geometry(marks);
            segments.extend(own_segments);
            labels.extend(own_labels);
            skipped += own_skipped;
        }
        variants.push(SymbolVariant {
            number: index + 1,
            segments,
            labels,
            fills,
            layer,
            skipped,
            name,
        });
    }
    if variants.is_empty() {
        return Err(io::Error::other(
            "Ingen FCW-symbolvariant med läsbar geometri hittades.",
        ));
    }
    Ok(variants)
}

fn read_group(
    payload: &[u8],
    group: fcw::EntityGroup,
    preserve_objects: bool,
) -> io::Result<(Vec<Mark>, usize)> {
    read_group_filled(payload, group, preserve_objects, None)
}

/// As `read_group`, starting inside a filled group whose 0x11 record (layer, colour,
/// offset) came just before.
fn read_group_filled(
    payload: &[u8],
    group: fcw::EntityGroup,
    preserve_objects: bool,
    filled: Option<(u16, u8, usize)>,
) -> io::Result<(Vec<Mark>, usize)> {
    let mut skipped = 0;
    let mut lines = Vec::new();
    let mut circles = Vec::new();
    let mut paths = Vec::new();
    let mut labels = Vec::new();
    let mut bitmaps: Vec<([f64; 4], Vec<u8>)> = Vec::new();
    let mut links: Vec<([f64; 4], String)> = Vec::new();
    // The layer and colour of every object, in the order the marks are made below.
    let mut line_layers = Vec::new();
    let mut circle_layers = Vec::new();
    let mut path_layers = Vec::new();
    // Whether each path is a filled area (EasyEL's solid fill style).
    let mut path_filled = Vec::new();
    let mut label_layers = Vec::new();
    let mut bitmap_layers = Vec::new();
    let mut link_layers = Vec::new();
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    let sheet_groups = fcw::sheet_groups(payload);
    // A filled (`0x11`) group: its layer and colour, and the outline gathered so far.
    let mut filling: Option<((u16, u8, usize), Vec<[f32; 4]>)> = filled.filter(|_| preserve_objects).map(|layer| (layer, Vec::new()));
    for (offset, tag, record) in fcw::records_at(&payload[..group.end], group.start) {
        let layer = (fcw::entity_layer(record), (tag >> 24) as u8, offset);
        if preserve_objects && fcw::is_fill_group(tag, record) {
            filling = Some((layer, Vec::new()));
            continue;
        }
        if let Some((rect, command)) = fcw::link_entity(tag, record) {
            link_layers.push(layer);
            links.push((rect.map(f64::from), command));
            continue;
        }
        if let Some((rect, bmp)) = fcw::bitmap_entity(tag, record) {
            let [x1, y1, x2, y2] = rect.map(f64::from);
            min_x = min_x.min(x1);
            max_x = max_x.max(x2);
            min_y = min_y.min(y1);
            max_y = max_y.max(y2);
            bitmap_layers.push(layer);
            bitmaps.push(([x1, y1, x2, y2], bmp.to_vec()));
            continue;
        }
        if let Some(([x, y], height, text, angle)) = fcw::rotated_text_entity(tag, record) {
            let [mut x, mut y, height] = [x, y, height].map(f64::from);
            // Alignment byte 58: 1 centres the text on its point, 4 centres it both ways
            // (button captions); the width is the usual estimate.
            // Along the text's own direction when it is turned.
            let (sin, cos) = f64::from(angle).sin_cos();
            if matches!(record.get(58), Some(1 | 4)) && !text.contains('\n') {
                let half = height * 0.6 * fcw::text_columns(&text) as f64 / 2.0;
                x -= half * cos;
                y -= half * sin;
            }
            if record.get(58) == Some(&4) {
                x += height / 2.0 * sin;
                y -= height / 2.0 * cos;
            }
            min_x = min_x.min(x);
            max_x = max_x.max(x + height * 0.6 * fcw::text_columns(&text) as f64);
            min_y = min_y.min(y);
            max_y = max_y.max(y + height);
            label_layers.push(layer);
            labels.push((x, y, height, text, angle));
            continue;
        }
        if preserve_objects {
            if let Some(([x, y], radius)) = fcw::circle_coordinates(tag, record) {
                let [x, y, radius] = [x, y, radius].map(f64::from);
                min_x = min_x.min(x - radius);
                max_x = max_x.max(x + radius);
                min_y = min_y.min(y - radius);
                max_y = max_y.max(y + radius);
                circle_layers.push(layer);
                circles.push([x, y, radius]);
                continue;
            }
        }
        let segments = if let Some(line) = fcw::line_coordinates(tag, record) {
            vec![line]
        } else if let Some(polygon) = fcw::path_coordinates(tag, record) {
            polygon
        } else if let Some(([x, y], radius, start, sweep)) = fcw::arc_coordinates(tag, record)
            .or_else(|| {
                fcw::circle_coordinates(tag, record)
                    .map(|(center, radius)| (center, radius, 0.0, std::f32::consts::TAU))
            })
        {
            let sides = (48.0 * sweep.abs() / std::f32::consts::TAU).ceil().max(1.0) as usize;
            let point = |index: usize| {
                let angle = start + sweep * index as f32 / sides as f32;
                let (sin, cos) = angle.sin_cos();
                [x + radius * cos, y + radius * sin]
            };
            (0..sides)
                .map(|index| {
                    let [x1, y1] = point(index);
                    let [x2, y2] = point(index + 1);
                    [x1, y1, x2, y2]
                })
                .collect()
        } else {
            skipped += 1;
            continue;
        };
        // The group's outline, once closed, becomes a filled area (e.g. a button).
        if let Some((fill_layer, gathered)) = &mut filling {
            gathered.extend(segments.iter().copied());
            if let Some(outline) = fcw::chain_outline_within(gathered, 0.001) {
                let ring: Vec<[f64; 4]> = (0..outline.len())
                    .map(|index| {
                        let [x1, y1] = outline[index];
                        let [x2, y2] = outline[(index + 1) % outline.len()];
                        [x1, y1, x2, y2].map(f64::from)
                    })
                    .collect();
                path_layers.push(*fill_layer);
                path_filled.push(true);
                paths.push(ring);
                filling = None;
            } else if gathered.len() > 512 {
                filling = None;
            }
        }
        let segments: Vec<_> = segments
            .into_iter()
            .map(|segment| segment.map(f64::from))
            .collect();
        for &[x1, y1, x2, y2] in &segments {
            min_x = min_x.min(x1.min(x2));
            max_x = max_x.max(x1.max(x2));
            min_y = min_y.min(y1.min(y2));
            max_y = max_y.max(y1.max(y2));
        }
        if preserve_objects && segments.len() > 1 {
            path_layers.push(layer);
            path_filled.push(fcw::filled_polygon(tag, record).is_some());
            paths.push(segments);
        } else {
            line_layers.extend(std::iter::repeat_n(layer, segments.len()));
            lines.extend(segments);
        }
    }
    if lines.is_empty()
        && circles.is_empty()
        && labels.is_empty()
        && paths.is_empty()
        && bitmaps.is_empty()
    {
        return Err(io::Error::other(
            "Inga linjer kunde läsas från FCW-ritningen.",
        ));
    }
    let scale = 360.0 / (max_x - min_x).max(max_y - min_y).max(1.0);
    let position = |x: f64, y: f64| {
        if preserve_objects {
            [x as f32, -y as f32]
        } else {
            [
                (40.0 + (x - min_x) * scale) as f32,
                (40.0 + (max_y - y) * scale) as f32,
            ]
        }
    };
    let names = fcw::layer_names(payload);
    let sheet = |layer: u16| -> String {
        let Some((_, name)) = names.iter().find(|(number, _)| *number == layer) else {
            return String::new();
        };
        if name.eq_ignore_ascii_case("RAM") {
            return super::sheets::label(1, super::FRAME_SHEET);
        }
        // EasyEL names a sheet layer `01 Belysning`: floor and sheet.
        match name.split_once(' ') {
            Some((floor, rest)) if floor.len() == 2 && floor.chars().all(|c| c.is_ascii_digit()) && !rest.trim().is_empty() => {
                name.clone()
            }
            _ => String::new(),
        }
    };
    let layers: Vec<(u16, u8, usize)> = line_layers
        .into_iter()
        .chain(circle_layers)
        .chain(path_layers)
        .chain(bitmap_layers)
        .chain(link_layers)
        .chain(label_layers)
        .collect();
    let marks: Vec<Mark> = lines
            .into_iter()
            .map(|[x1, y1, x2, y2]| Mark::new(Tool::Wire, position(x1, y1), position(x2, y2)))
            .chain(circles.into_iter().map(|[x, y, radius]| {
                Mark::new(Tool::Circle, position(x, y), position(x + radius, y))
            }))
            .chain(paths.into_iter().zip(path_filled).map(|(segments, filled)| {
                let [x, y, _, _] = segments[0];
                let anchor = position(x, y);
                let relative = |x, y| {
                    let [x, y] = position(x, y);
                    [x - anchor[0], y - anchor[1]]
                };
                let mut mark = Mark::new(Tool::Path, anchor, anchor);
                if filled {
                    mark.fills = vec![segments.iter().map(|&[x, y, _, _]| relative(x, y)).collect()];
                }
                mark.segments = segments
                    .into_iter()
                    .map(|[x1, y1, x2, y2]| [relative(x1, y1), relative(x2, y2)])
                    .collect();
                mark
            }))
            .chain(bitmaps.into_iter().map(|([x1, y1, x2, y2], bmp)| {
                // Top-left and bottom-right corner on screen (y grows downwards).
                let mut mark = Mark::new(Tool::Image, position(x1, y2), position(x2, y1));
                mark.bitmap = bmp;
                mark
            }))
            .chain(links.into_iter().map(|([x1, y1, x2, y2], command)| {
                let mut mark = Mark::new(Tool::Link, position(x1, y2), position(x2, y1));
                mark.text = command;
                mark
            }))
            .chain(labels.into_iter().map(|(x, y, height, text, angle)| {
                let mut mark = Mark::new(
                    Tool::Text,
                    position(x, y),
                    position(
                        x + height * 0.6 * fcw::text_columns(&text) as f64,
                        y + height,
                    ),
                );
                mark.text = text;
                mark.angle = angle.to_degrees();
                mark
            }))
            .collect();
    let marks = marks
        .into_iter()
        .zip(layers)
        .map(|(mut mark, (layer, color, offset))| {
            // The EasyEL sheet group holding the object; the frame stays on its own.
            mark.sheet = match fcw::sheet_at(&sheet_groups, offset) {
                Some(group) if !sheet(layer).ends_with(super::FRAME_SHEET) && is_sheet_label(group) => group.to_string(),
                _ => sheet(layer),
            };
            // Its own layer when that is not the sheet (walls, windows, doors on Stomme).
            if preserve_objects {
                if let Some((_, name)) = names.iter().find(|(number, _)| *number == layer) {
                    if *name != mark.sheet && !name.eq_ignore_ascii_case("RAM") {
                        mark.layer.clone_from(name);
                    }
                }
            }
            // Colour 1 is EasyEL's drawing green, which EasyCraftEL draws by default.
            if preserve_objects && color != 1 {
                mark.color = Some(super::fastcad_color(u16::from(color)));
            }
            // Linjebredd: lines, arcs, circles and outlines drawn with a wide pen.
            if preserve_objects && !matches!(mark.tool, Tool::Text | Tool::Image | Tool::Link) {
                if let Some(width) = payload.get(offset..).and_then(fcw::line_width) {
                    mark.pen = width;
                }
            }
            mark
        })
        .collect();
    Ok((marks, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_drawing_has_frame_and_house() {
        let bytes = crate::symbol_library::find("#Symbol\\Ovning\\CAD\\huset\\hus1.fcw").unwrap();
        let (frame_only, _) = import(bytes).unwrap();
        let (marks, _) = import_drawing(bytes).unwrap();
        assert!(
            marks.len() > frame_only.len() + 20,
            "{} vs {}",
            marks.len(),
            frame_only.len()
        );
        assert!(marks.iter().any(|mark| mark.text.contains("Rita huset")));
        assert!(marks.iter().any(
            |mark| mark.text.starts_with("Välj Rita -> Linje") && mark.text.lines().count() > 3
        ));
        assert!(marks.iter().any(|mark| mark.text == "Nästa >>"));
        let next = marks
            .iter()
            .find(|mark| mark.tool == Tool::Link && mark.text.starts_with("LOADM"))
            .unwrap();
        assert_eq!(next.text, "LOADM;#Symbol\\Ovning\\CAD\\huset\\hus2.FCW;");
        assert!(
            next.end[0] > next.start[0] && next.end[1] > next.start[1],
            "top left to bottom right"
        );
        assert!(
            marks.iter().any(|mark| mark.tool == Tool::Link
                && mark.text.starts_with("OPENURL;https://pkdata.se/"))
        );
        let house = marks
            .iter()
            .find(|mark| mark.tool == Tool::Image)
            .expect("the house picture");
        assert_eq!(
            crate::bitmap::decode(&house.bitmap).map(|(w, h, _)| (w, h)),
            Some((200, 200))
        );
        assert!(house.start[0] < house.end[0] && house.start[1] < house.end[1]);
    }

    #[test]
    fn empty_original_supply_template_does_not_invent_geometry() {
        let (_, bytes) = crate::symbol_library::entries()
            .find(|(name, _)| name.eq_ignore_ascii_case("Vertikal/Yttre/Apparater/MATNING.FCW"))
            .unwrap();
        let payload = fcw::decode_payload(bytes).unwrap();
        let (offset, tag, record) = fcw::records_at(&payload, 0x100).last().unwrap();
        assert_eq!(tag, 0x1100);
        assert_eq!(offset + record.len(), payload.len());
        assert!(symbol_variants(bytes).is_err());
    }

    #[test]
    fn reads_original_signal_line_records_with_zero_high_tag_byte() {
        let (_, bytes) = crate::symbol_library::entries()
            .find(|(name, _)| name.eq_ignore_ascii_case("StyrRegler/Signallinjer.FCW"))
            .unwrap();
        let (marks, _) = import(bytes).unwrap();
        assert!(marks.iter().any(|mark| mark.tool == Tool::Wire));
    }

    #[test]
    fn reads_short_group_headers_in_fuse_and_earth_symbols() {
        for expected in [
            "Ovning/inkopplingsschema/Fuse.FCW",
            "Horison/Yttre/JORDPLIN.FCW",
        ] {
            let (_, bytes) = crate::symbol_library::entries()
                .find(|(name, _)| name.eq_ignore_ascii_case(expected))
                .unwrap();
            let (marks, _) = import(bytes).unwrap();
            assert!(
                marks.iter().any(|mark| mark.tool == Tool::Wire),
                "{expected}"
            );
        }
    }

    #[test]
    fn keeps_original_cabinet_label_inside_symbol() {
        let (_, bytes) = crate::symbol_library::entries()
            .find(|(name, _)| name.eq_ignore_ascii_case("Byggel/Bygg/Skap.FCW"))
            .unwrap();
        let variants = symbol_variants(bytes).unwrap();
        assert!(
            variants
                .iter()
                .flat_map(|variant| &variant.labels)
                .any(|label| label.text == "G")
        );
    }

    #[test]
    fn outlet_variants_add_their_marks_to_the_shared_half_circle() {
        let (_, bytes) = crate::symbol_library::entries()
            .find(|(name, _)| name.eq_ignore_ascii_case("Byggel/uttag/UttagN.FCW"))
            .unwrap();
        let variants = symbol_variants(bytes).unwrap();
        let variant = |number| {
            variants
                .iter()
                .find(|variant| variant.number == number)
                .unwrap()
        };
        let radius = 122.6 * SYMBOL_SCALE;
        for number in 1..=4 {
            let points: Vec<[f32; 2]> =
                variant(number).segments.iter().flatten().copied().collect();
            // The half circle hangs below its centre (y = -radius) down to the origin.
            assert!(
                points.iter().any(|[x, y]| x.abs() < 0.5 && y.abs() < 0.5),
                "variant {number}"
            );
            assert!(
                points.iter().all(|[_, y]| *y < 0.5),
                "variant {number} reaches below the origin"
            );
            assert!(points.iter().any(|[x, _]| (x.abs() - radius).abs() < 0.5));
        }
        let earth_line = |number| {
            variant(number).segments.iter().any(|[[x1, y1], [x2, y2]]| {
                y1.abs() < 0.01 && y2.abs() < 0.01 && (x2 - x1).abs() > radius * 1.9
            })
        };
        assert!(!earth_line(2), "Ojordat uttag has no earth line");
        assert!(earth_line(3), "Jordat uttag has its earth line");
        assert!(
            variants.iter().all(|variant| variant.fills.is_empty()),
            "UttagN is unfilled"
        );
        assert!(
            variants
                .iter()
                .skip(1)
                .all(|variant| variant.layer == Some(50)),
            "outlets are on layer 50"
        );
    }

    #[test]
    fn filled_outlet_symbol_carries_its_solid_half_circle() {
        let (_, bytes) = crate::symbol_library::entries()
            .find(|(name, _)| name.eq_ignore_ascii_case("Byggel/uttag/UttagNif.FCW"))
            .unwrap();
        let variants = symbol_variants(bytes).unwrap();
        assert!(
            variants
                .iter()
                .skip(1)
                .all(|variant| !variant.fills.is_empty())
        );
        let radius = 122.6 * SYMBOL_SCALE;
        let points: Vec<[f32; 2]> = variants[1].fills.iter().flatten().copied().collect();
        // Bands of the half circle hanging from y = -radius down to the origin.
        assert!(points.iter().all(|[_, y]| *y < 0.5 && *y > -radius - 0.5));
        assert!(points.iter().any(|[x, _]| (x.abs() - radius).abs() < 1.0));
        // The half circle outline itself is loose geometry after the groups.
        let outline: Vec<[f32; 2]> = variants[1].segments.iter().flatten().copied().collect();
        assert!(outline.iter().any(|[x, y]| x.abs() < 0.5 && y.abs() < 0.5));
    }

    #[test]
    fn reads_spot_base_geometry_separately_from_marked_variants() {
        let (_, bytes) = crate::symbol_library::entries()
            .find(|(name, _)| name.eq_ignore_ascii_case("Byggel/Lampor/Spot.FCW"))
            .unwrap();
        let (marks, _) = import(bytes).unwrap();
        assert!(marks.iter().any(|mark| mark.tool == Tool::Circle));
        assert!(
            marks
                .iter()
                // Reflector arc: start 1.864 rad, sweep 2.593 rad → 20 segments.
                .any(|mark| mark.tool == Tool::Path && mark.segments.len() == 20)
        );
        let variants = symbol_variants(bytes).unwrap();
        assert_eq!(variants[0].number, 0);
        assert_eq!(variants[1].name.as_deref(), Some("A"));
        assert_eq!(variants[2].name.as_deref(), Some("B"));
    }

    #[test]
    fn keeps_original_resistor_rectangle_as_one_editable_path() {
        let (marks, _) = import(include_bytes!("../fcw/resistor-icon.fcw")).unwrap();
        assert_eq!(marks.len(), 3);
        let path = marks.iter().find(|mark| mark.tool == Tool::Path).unwrap();
        assert_eq!(path.segments.len(), 4);
        assert_eq!(path.segments[0][0], path.segments[3][1]);
        let round_trip: Mark = serde_json::from_slice(&serde_json::to_vec(path).unwrap()).unwrap();
        assert_eq!(round_trip.segments, path.segments);
    }

    #[test]
    fn reads_swedish_text_from_original_sheet() {
        let (_, bytes) = crate::symbol_library::entries()
            .find(|(name, _)| name.eq_ignore_ascii_case("Ovning/CAD/box/bage1.FCW"))
            .unwrap();
        let (marks, _) = import(bytes).unwrap();
        assert!(
            marks
                .iter()
                .any(|mark| mark.tool == Tool::Text && mark.text == "NÄSTA BLAD")
        );
    }

    #[test]
    fn downlight_diagonal_endpoints_match_original_circle_radius() {
        let (_, bytes) = crate::symbol_library::entries()
            .find(|(name, _)| name.eq_ignore_ascii_case("Byggel/Lampor/Downlights.FCW"))
            .unwrap();
        let payload = fcw::decode_payload(bytes).unwrap();
        let group = fcw::entity_groups(&payload).nth(1).unwrap();
        let mut records = fcw::records_at(&payload[..group.end], group.start);
        let line = records
            .find_map(|(_, tag, record)| fcw::line_coordinates(tag, record))
            .unwrap();
        let ([x, y], radius) = records
            .find_map(|(_, tag, record)| fcw::circle_coordinates(tag, record))
            .unwrap();
        assert!(((line[0] - x).hypot(line[1] - y) - radius).abs() < 0.01);
        assert_eq!(symbol_variants(bytes).unwrap()[1].segments.len(), 50);
        let group = fcw::entity_groups(&payload).nth(1).unwrap();
        let (marks, _) = read_group(&payload, group, true).unwrap();
        assert_eq!(marks.len(), 3);
        let circle = marks.iter().find(|mark| mark.tool == Tool::Circle).unwrap();
        assert!((circle.end[0] - circle.start[0] - radius).abs() < 0.01);
    }

    #[test]
    fn reads_symbol_without_group_marker() {
        let (_, bytes) = crate::symbol_library::entries()
            .find(|(name, _)| name.eq_ignore_ascii_case("Byggel/Bygg/Sangbord.FCW"))
            .unwrap();
        let variants = symbol_variants(bytes).unwrap();
        assert_eq!(variants[0].segments.len(), 4);
        assert_eq!(variants[0].skipped, 2);
    }

    #[test]
    fn separates_coil_symbol_variants() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("EasyEL Demo/Symbol/Elektronik/Passiva/Spole.FCW");
        let Ok(bytes) = std::fs::read(path) else {
            return;
        };
        let payload = fcw::decode_payload(&bytes).unwrap();
        let groups: Vec<_> = fcw::entity_groups(&payload).collect();
        let variants = symbol_variants(&bytes).unwrap();
        assert!(variants.len() >= 5);
        assert_eq!(variants[0].number, 1);
        assert_eq!(variants[0].skipped, 2);
        assert!(groups.len() >= 5);
        assert_eq!(groups[0].separator, Some(1));
        let inserts: Vec<_> = fcw::records_at(&payload[..groups[0].end], groups[0].start)
            .filter_map(|(_, tag, record)| fcw::translated_insert(tag, record))
            .collect();
        assert_eq!(inserts, [(12, [5.0, -2.5]), (12, [-5.0, -2.5])]);
        assert!(groups.windows(2).all(|pair| pair[0].end < pair[1].start));
        assert_eq!(
            fcw::records_at(&payload[..groups[0].end], groups[0].start).count(),
            4
        );
    }

    #[test]
    fn imports_resistor_outline_from_original_icon() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("EasyEL Demo/ikoner/Elektronik/El1.FCW");
        let Ok(bytes) = std::fs::read(path) else {
            return;
        };
        let variants = symbol_variants(&bytes).unwrap();
        assert_eq!(variants[0].segments.len(), 6);
        assert_eq!(variants[0].skipped, 1);
        assert_eq!(variants[0].segments[5][1], variants[0].segments[2][0]);
    }

    #[test]
    fn imports_known_schematic_line_coordinates() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("EasyEL Demo/Kretsschema.fcw");
        let Ok(bytes) = std::fs::read(path) else {
            return;
        };
        let (marks, skipped) = import(&bytes).unwrap();
        assert!(marks.len() >= 2);
        assert!(skipped > 0);
        assert!(marks[0].start[1] == marks[0].end[1]);
        assert!(marks[0].start[0] < marks[0].end[0]);
        assert!((marks[0].end[0] - marks[0].start[0] - 400.001).abs() < 0.01);
        assert!((marks[0].start[1] + 265.001).abs() < 0.01);
    }
}
