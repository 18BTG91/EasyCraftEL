use super::{Mark, Tool, fcw};
use fcw::{Colored, Entity};
use std::io;

/// Empty original EasyEL sheet used as the container for exported geometry.
fn template() -> io::Result<&'static [u8]> {
    #[cfg(feature = "inbyggd-easyel")]
    let bytes: Option<&'static [u8]> =
        Some(include_bytes!("../../../assets/symbols/Vertikal/Yttre/Apparater/MATNING.FCW"));
    #[cfg(not(feature = "inbyggd-easyel"))]
    let bytes = crate::easyel_files::file("Symbol/Vertikal/Yttre/Apparater/MATNING.FCW");
    bytes.ok_or_else(|| io::Error::other("FCW sparas med en mall från EasyEL, och ingen EasyEL hittades på datorn"))
}

/// The FastCAD colour number nearest an object's own colour; 1 for the drawing colour.
fn color_number(color: Option<[u8; 3]>) -> u8 {
    let Some([r, g, b]) = color else {
        return 1;
    };
    let distance = |number: u16| {
        let [r2, g2, b2] = super::fastcad_color(number);
        [(r, r2), (g, g2), (b, b2)]
            .iter()
            .map(|&(a, b)| (i32::from(a) - i32::from(b)).pow(2))
            .sum::<i32>()
    };
    (0_u16..256)
        .min_by_key(|&number| distance(number))
        .map_or(1, |number| number as u8)
}

/// The FCW objects (y up) for one mark; empty when FCW export has nothing for it yet.
fn entities(mark: &Mark) -> Vec<Entity> {
    let [x, y] = mark.start;
    let flip = |[x1, y1]: [f32; 2], [x2, y2]: [f32; 2]| Entity::Line([x1, -y1, x2, -y2]);
    let mut entities: Vec<Entity> = match mark.tool {
        Tool::Wall | Tool::Wire => vec![flip(mark.start, mark.end)],
        // A filled path is written as its filled outline below.
        Tool::Path if !mark.fills.is_empty() => Vec::new(),
        Tool::Path | Tool::ImportedSymbol => mark
            .segments
            .iter()
            .map(|&[[x1, y1], [x2, y2]]| flip([x + x1, y + y1], [x + x2, y + y2]))
            .collect(),
        Tool::Resistor | Tool::Capacitor => super::original_symbol_segments(mark.tool)
            .iter()
            .map(|[a, b]| flip([x + a.x, y + a.y], [x + b.x, y + b.y]))
            .collect(),
        Tool::Circle => {
            let radius = (mark.end[0] - x).hypot(mark.end[1] - y);
            if radius > 0.0 { vec![Entity::Circle([x, -y], radius)] } else { Vec::new() }
        }
        Tool::Link if !mark.text.trim().is_empty() => {
            vec![Entity::Link([x, -y, mark.end[0], -mark.end[1]], mark.text.clone())]
        }
        Tool::Image if mark.bitmap.starts_with(b"BM") => {
            vec![Entity::Image([x, -y, mark.end[0], -mark.end[1]], mark.bitmap.clone())]
        }
        Tool::Text if !mark.text.trim().is_empty() => {
            let height = (mark.end[1] - y).abs().max(0.1);
            vec![Entity::Text([x, -y], height, mark.text.clone(), mark.angle.to_radians())]
        }
        _ => Vec::new(),
    };
    // Filled areas: imported ones, symbols' solid parts, FSTYLE solid shapes.
    for outline in &mark.fills {
        let points: Vec<[f32; 2]> = outline.iter().map(|&[px, py]| [x + px, -(y + py)]).collect();
        if points.len() >= 3 {
            entities.push(Entity::Polygon(points, true));
        }
    }
    // Symbol names, terminal numbers and dimension values.
    for label in &mark.labels {
        if label.text.trim().is_empty() {
            continue;
        }
        let height = (label.start[1] - label.end[1]).abs().max(0.1);
        let [lx, ly] = [x + label.start[0], y + label.start[1]];
        entities.push(Entity::Text([lx, -ly], height, label.text.clone(), 0.0));
    }
    entities
}

/// Builds an FCW file with the drawing's lines, circles, texts, pictures and buttons
/// in their colours, and its sheets with `active_sheet` shown. Returns the file and
/// the number of marks that could not be exported (empty objects and the like).
pub fn export(
    marks: &[Mark],
    white_background: bool,
    active_sheet: &str,
    info: &[Vec<u8>],
) -> io::Result<(Vec<u8>, usize)> {
    // Each sheet becomes a layer named as in EasyEL (`01 Belysning`), numbered
    // from 0x130 like EasyEL's own; the frame goes on RAM (0x101).
    let mut layers: Vec<(u16, String)> = Vec::new();
    let mut layer_of = |sheet: &str| -> u16 {
        if sheet.is_empty() {
            return 1;
        }
        let (floor, name) = super::sheets::split(sheet);
        let name = if name == super::FRAME_SHEET { "RAM".to_string() } else { super::sheets::label(floor, name) };
        if let Some((number, _)) = layers.iter().find(|(_, known)| *known == name) {
            return *number;
        }
        let number = if name == "RAM" {
            0x101
        } else {
            0x130 + layers.iter().filter(|(number, _)| *number >= 0x130).count() as u16
        };
        layers.push((number, name));
        number
    };
    // Objects by sheet; those on no sheet (and the frame, shown on every sheet) first.
    let is_sheet = |sheet: &str| !sheet.is_empty() && super::sheets::split(sheet).1 != super::FRAME_SHEET;
    let mut common = Vec::new();
    let mut by_sheet: Vec<(&str, Vec<Colored>)> = Vec::new();
    let mut skipped = 0;
    for mark in marks {
        let color = color_number(mark.color);
        let layer = layer_of(&mark.sheet);
        let found = entities(mark);
        if found.is_empty() {
            skipped += 1;
        }
        let width = mark.pen.max(0.0);
        let found = found.into_iter().map(|entity| {
            // Texts keep the thin pen.
            let width = if matches!(entity, Entity::Line(..) | Entity::Circle(..) | Entity::Polygon(..)) { width } else { 0.0 };
            Colored { entity, color, layer, width }
        });
        if is_sheet(&mark.sheet) {
            match by_sheet.iter_mut().find(|(sheet, _)| *sheet == mark.sheet) {
                Some((_, list)) => list.extend(found),
                None => by_sheet.push((mark.sheet.as_str(), found.collect())),
            }
        } else {
            common.extend(found);
        }
    }
    if common.is_empty() && by_sheet.is_empty() {
        return Err(io::Error::other(
            "Ritningen saknar något som kan exporteras till FCW.",
        ));
    }
    if is_sheet(active_sheet) && !by_sheet.iter().any(|(sheet, _)| *sheet == active_sheet) {
        by_sheet.push((active_sheet, Vec::new()));
    }
    // EasyEL's sheets (S: in its status bar) are groups: the sheet record opens one
    // and holds that sheet's objects. The first sheet is the one EasyEL shows.
    by_sheet.sort_by(|(a, _), (b, _)| (*a != active_sheet, *a).cmp(&(*b != active_sheet, *b)));
    // As in EasyEL's own drawings, the shown sheet's group encloses the other sheets.
    let mut written = common;
    let open = |sheet: &str, active: bool| Colored { entity: Entity::Sheet(sheet.to_string(), active), color: 1, layer: 1, width: 0.0 };
    let close = || Colored { entity: Entity::SheetEnd, color: 1, layer: 1, width: 0.0 };
    let mut sheets = by_sheet.into_iter();
    if let Some((shown, objects)) = sheets.next() {
        written.push(open(shown, true));
        written.extend(objects);
        for (sheet, objects) in sheets {
            written.push(open(sheet, false));
            written.extend(objects);
            written.push(close());
        }
        written.push(close());
    }
    if !info.is_empty() || written.iter().any(|colored| matches!(colored.entity, Entity::Sheet(..))) {
        layers.push((fcw::INFO_LAYER, "Info (hidden)".to_string()));
    }
    layers.sort();
    Ok((fcw::write_entities(template()?, &written, &layers, Some(white_background), info)?, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(tool: Tool, start: [f32; 2], end: [f32; 2]) -> Mark {
        Mark {
            tool,
            start,
            end,
            segments: Vec::new(),
            text: String::new(),
            labels: Vec::new(),
            fills: Vec::new(),
            bitmap: Vec::new(),
            sheet: String::new(),
            style: String::new(),
            color: None,
            other_language: String::new(),
            pen: 0.0,
            wall: 0.0,
            angle: 0.0,
            link: String::new(),
            layer: String::new(),
        }
    }

    #[test]
    fn exported_lines_round_trip_through_fcw_import() {
        let mut text = mark(Tool::Text, [10.0, -40.0], [40.0, -45.0]);
        text.text = "Kök 1".into();
        let mut turned = mark(Tool::Text, [200.0, -100.0], [230.0, -105.0]);
        turned.text = "Hiss".into();
        turned.angle = 90.0;
        let mut circle = mark(Tool::Circle, [100.0, -100.0], [110.0, -100.0]);
        circle.color = Some([220, 0, 0]);
        circle.sheet = "01 Ritram".into();
        let mut symbol = mark(Tool::ImportedSymbol, [200.0, -200.0], [200.0, -200.0]);
        symbol.segments = vec![[[0.0, 0.0], [0.0, -20.0]]];
        symbol.labels = vec![crate::SymbolLabel { start: [5.0, -5.0], end: [20.0, -9.0], text: "K1".into() }];
        symbol.sheet = "02 Kraft".into();
        let mut button = mark(Tool::Link, [10.0, -20.0], [60.0, -5.0]);
        button.text = "|loadm;#Demo.fcw;".into();
        let mut picture = mark(Tool::Image, [300.0, -300.0], [340.0, -260.0]);
        // A 1 x 1 red 24-bit BMP.
        picture.bitmap = [
            &b"BM"[..], &58_u32.to_le_bytes(), &[0; 4], &54_u32.to_le_bytes(), &40_u32.to_le_bytes(),
            &1_i32.to_le_bytes(), &1_i32.to_le_bytes(), &1_u16.to_le_bytes(), &24_u16.to_le_bytes(),
            &[0; 24], &[0, 0, 255, 0],
        ]
        .concat();
        let marks = [
            button,
            picture,
            mark(Tool::Wall, [0.0, 0.0], [400.0, 0.0]),
            mark(Tool::Wire, [400.0, 0.0], [400.0, -300.0]),
            text,
            turned,
            circle,
            symbol,
            mark(Tool::Link, [0.0, 0.0], [1.0, 1.0]),
        ];
        let (file, skipped) = export(&marks, true, "02 Kraft", &[]).unwrap();
        assert_eq!(skipped, 1);
        let payload = fcw::decode_payload(&file).unwrap();
        // EasyEL opens it on white, looking at the drawing (size and centre in 0x200).
        assert_eq!(fcw::white_background(&payload), Some(true));
        let (info, _, _) = fcw::records_at(&payload, 0x100).find(|(_, tag, _)| *tag == 0x200).unwrap();
        let view: Vec<f32> = payload[info + 58..info + 74]
            .chunks_exact(4)
            .map(|bytes| f32::from_le_bytes(bytes.try_into().unwrap()))
            .collect();
        assert!(view[0] >= 400.0 && (view[2] - 200.0).abs() < 30.0, "{view:?}");
        // The frame layer carries EasyEL's RAM flags.
        let (_, _, table) = fcw::records_at(&payload, 0x100).find(|(_, tag, _)| *tag == 0x300).unwrap();
        assert!(table.windows(8).any(|entry| entry == [1, 1, 0x82, 0, 0xff, 0xff, b'R', b'A']));
        let records: Vec<_> = fcw::walk_entities(&payload, 0x100).collect();
        let lines: Vec<_> = records
            .iter()
            .filter_map(|(_, tag, record)| fcw::line_coordinates(*tag, record))
            .collect();
        assert_eq!(lines[..2], [[0.0, 0.0, 400.0, 0.0], [400.0, 0.0, 400.0, 300.0]]);
        // The red circle carries colour 2 in its tag and pen byte.
        let (_, tag, record) = records.iter().find(|(_, tag, _)| tag & 0xff_ffff == 6).unwrap();
        assert_eq!((tag >> 24, record[8]), (2, 2));
        assert_eq!(fcw::circle_coordinates(*tag, record), Some(([100.0, 100.0], 10.0)));
        let texts: Vec<_> = records
            .iter()
            .filter_map(|(_, tag, record)| fcw::text_entity(*tag, record))
            .collect();
        assert_eq!(texts, [([10.0, 40.0], 5.0, "Kök 1".to_string()), ([205.0, 205.0], 4.0, "K1".to_string())]);

        // EasyEL's sheet records: the active one first in its flags.
        let sheets: Vec<_> = fcw::walk_entities(&payload, 0x100)
            .filter(|(_, tag, _)| tag & 0xff_ffff == 0x29)
            .map(|(_, _, record)| (record[28], fcw::sheet_name(record)))
            .collect();
        assert_eq!(sheets, [(3, "02 Kraft".to_string())]);
        // Opened again, EasyCraftEL shows that sheet.
        let mut studio = crate::Studio::default();
        studio.open_original_example("export", &file);
        assert_eq!(studio.active_sheet(), "02 Kraft");
        let (imported, _) = crate::fcw_import::import_drawing(&file).unwrap();
        assert!(imported.iter().any(|mark| mark.tool == Tool::Link && mark.text == "|loadm;#Demo.fcw;"));
        assert!(imported.iter().any(|mark| mark.tool == Tool::Image && mark.bitmap.len() == 58));
        assert!(imported.iter().any(|mark| mark.tool == Tool::Text && mark.text == "Kök 1" && mark.start == [10.0, -40.0]));
        assert!(imported.iter().any(|mark| mark.tool == Tool::Text && mark.text == "Hiss" && (mark.angle - 90.0).abs() < 0.01));
        // Sheets travel as layers.
        assert!(imported.iter().any(|mark| mark.text == "K1" && mark.sheet == "02 Kraft"));
        assert!(imported.iter().any(|mark| mark.tool == Tool::Circle && mark.sheet == "01 Ritram"));
        assert!(imported.iter().any(|mark| mark.text == "Kök 1" && mark.sheet.is_empty()));
        assert!(imported.iter().any(|mark| mark.tool == Tool::Text && mark.text == "K1"));
        assert!(imported.iter().any(|mark| mark.tool == Tool::Circle && mark.start == [100.0, -100.0]));
    }

    #[test]
    fn line_widths_go_out_and_come_back() {
        let mut thick = mark(Tool::Path, [10.0, -10.0], [10.0, -10.0]);
        thick.segments = vec![[[0.0, 0.0], [50.0, 0.0]]];
        thick.pen = 1.5;
        let thin = mark(Tool::Circle, [80.0, -10.0], [85.0, -10.0]);
        let (file, _) = export(&[thick, thin], false, "", &[]).unwrap();
        let (marks, _) = crate::fcw_import::import_drawing(&file).unwrap();
        let pens: Vec<f32> = marks.iter().map(|mark| mark.pen).collect();
        assert!(pens.contains(&1.5) && pens.contains(&0.0), "{pens:?}");
    }

    #[test]
    fn original_examples_export_and_reopen() {
        for &(title, bytes) in crate::demo_drawings::drawings() {
            let (marks, _) = crate::fcw_import::import_drawing(bytes).unwrap();
            let payload = fcw::decode_payload(bytes).unwrap();
            let white = fcw::white_background(&payload).unwrap_or(false);
            let shown = fcw::active_sheet(&payload).unwrap_or_default();
            let (file, skipped) = export(&marks, white, &shown, &fcw::info_records(&payload)).unwrap_or_else(|error| panic!("{title}: {error}"));
            let (reopened, _) = crate::fcw_import::import(&file)
                .unwrap_or_else(|error| panic!("{title} reopen: {error}"));
            assert!(!reopened.is_empty(), "{title}");
            println!(
                "{title}: {} objects exported, {skipped} skipped",
                marks.len() - skipped
            );
            if let Some(directory) = std::env::var_os("EASYCRAFTEL_FCW_EXPORT_DIR") {
                std::fs::write(
                    std::path::Path::new(&directory).join(format!("{title}.fcw")),
                    &file,
                )
                .unwrap();
            }
        }
    }

    #[test]
    fn original_colours_survive_import_and_export() {
        // Installation: frame blue (3), walls dark green (83), furniture light grey (253).
        let (_, bytes) = crate::demo_drawings::drawings()[0];
        let (marks, _) = crate::fcw_import::import_drawing(bytes).unwrap();
        assert!(marks.iter().any(|mark| mark.color == Some(crate::fastcad_color(83))));
        let (file, _) = export(&marks, true, "", &[]).unwrap();
        let payload = fcw::decode_payload(&file).unwrap();
        let colors: std::collections::BTreeSet<u32> = fcw::walk_entities(&payload, 0x100)
            .map(|(_, tag, _)| tag >> 24)
            .collect();
        for color in [3, 83, 253] {
            assert!(colors.contains(&color), "{color} not in {colors:?}");
        }
    }

    #[test]
    fn empty_drawing_is_rejected() {
        assert!(export(&[mark(Tool::Text, [0.0, 0.0], [0.0, 0.0])], true, "", &[]).is_err());
    }
}
