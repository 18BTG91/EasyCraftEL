use super::{Mark, Tool};
use std::fmt::Write as _;

#[cfg(test)]
pub fn export(marks: &[Mark]) -> (String, usize) {
    export_with(marks, 1.0, false, false)
}

/// A DXF layer name made from a sheet name ("0" for none).
fn layer_name(sheet: &str) -> String {
    let name: String = sheet
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' })
        .collect();
    if name.is_empty() { "0".into() } else { name }
}

/// The AutoCAD colour number nearest to `color`.
fn nearest_aci(color: [u8; 3]) -> i32 {
    let distance = |other: [u8; 3]| (0..3).map(|i| (i32::from(color[i]) - i32::from(other[i])).pow(2)).sum::<i32>();
    // 7 is black on white paper and white on black.
    let seven = if distance([0, 0, 0]) < distance([255, 255, 255]) { [0, 0, 0] } else { [255, 255, 255] };
    (1..=255).min_by_key(|&number| distance(if number == 7 { seven } else { aci(number).unwrap_or([0, 0, 0]) })).unwrap_or(7)
}

/// DWG/DXF-inställningar (ACADOPT): `scale` turns mm into the file's unit;
/// `sheet_layers` puts each sheet on a layer of its own; `colors` keeps the objects'
/// own colours (otherwise everything is the layer's colour).
pub fn export_with(marks: &[Mark], scale: f32, sheet_layers: bool, colors: bool) -> (String, usize) {
    let mut output = String::from("0\nSECTION\n2\nENTITIES\n");
    let mut skipped = 0;
    for original in marks {
        let mut scaled = original.clone();
        if scale != 1.0 {
            super::geometry::transform(&mut scaled, &|p| (p.to_vec2() * scale).to_pos2(), scale);
        }
        let mark = &scaled;
        let layer = if sheet_layers { layer_name(&mark.sheet) } else { "0".into() };
        let ink = match mark.color.filter(|_| colors) {
            Some(color) => format!("62\n{}\n", nearest_aci(color)),
            None => String::new(),
        };
        let [x, y] = mark.start;
        let mut line = |[x1, y1]: [f32; 2], [x2, y2]: [f32; 2]| {
            let _ = write!(
                output,
                "0\nLINE\n8\n{layer}\n{ink}10\n{x1}\n20\n{}\n11\n{x2}\n21\n{}\n",
                -y1, -y2
            );
        };
        match mark.tool {
            Tool::Wall | Tool::Wire => line(mark.start, mark.end),
            Tool::Path | Tool::ImportedSymbol => {
                for &[[x1, y1], [x2, y2]] in &mark.segments {
                    line([x + x1, y + y1], [x + x2, y + y2]);
                }
            }
            Tool::Resistor | Tool::Capacitor => {
                for [start, end] in super::original_symbol_segments(mark.tool) {
                    line([x + start.x, y + start.y], [x + end.x, y + end.y]);
                }
            }
            Tool::Circle => {
                let radius = (mark.end[0] - x).hypot(mark.end[1] - y);
                let _ = write!(
                    output,
                    "0\nCIRCLE\n8\n{layer}\n{ink}10\n{x}\n20\n{}\n40\n{radius}\n",
                    -y
                );
            }
            Tool::Text => {
                let height = (mark.start[1] - mark.end[1]).abs().max(0.1);
                for (row, text) in mark.text.lines().enumerate() {
                    let _ = write!(
                        output,
                        "0\nTEXT\n8\n{layer}\n{ink}10\n{x}\n20\n{}\n40\n{height}\n50\n{}\n1\n{text}\n",
                        -(y + row as f32 * height * 1.5),
                        mark.angle
                    );
                }
            }
            _ => skipped += 1,
        }
    }
    output.push_str("0\nENDSEC\n0\nEOF\n");
    (output, skipped)
}

/// One DXF object: its type and its group codes in file order.
struct Entity<'a> {
    kind: &'a str,
    codes: Vec<(i32, &'a str)>,
}

impl<'a> Entity<'a> {
    fn text(&self, code: i32) -> Option<&'a str> {
        self.codes.iter().find(|(known, _)| *known == code).map(|(_, value)| *value)
    }

    fn number(&self, code: i32) -> Option<f64> {
        self.text(code)?.trim().parse::<f64>().ok().filter(|n| n.is_finite())
    }

    fn point(&self, x: i32) -> Option<[f64; 2]> {
        Some([self.number(x)?, self.number(x + 10)?])
    }
}

/// A block definition: its base point and objects.
struct Block<'a> {
    base: [f64; 2],
    entities: Vec<Entity<'a>>,
}

/// What an object is drawn with, in the file's coordinates.
enum Shape {
    Lines(Vec<[[f64; 2]; 2]>),
    Circle([f64; 2], f64),
    Text { at: [f64; 2], height: f64, angle: f64, text: String },
}

/// Where a block is put: scale, rotation (degrees) and position after the base point.
#[derive(Clone, Copy)]
struct Placing {
    base: [f64; 2],
    scale: [f64; 2],
    angle: f64,
    at: [f64; 2],
}

impl Placing {
    const NONE: Self = Self { base: [0.0; 2], scale: [1.0; 2], angle: 0.0, at: [0.0; 2] };

    fn apply(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let (x, y) = ((x - self.base[0]) * self.scale[0], (y - self.base[1]) * self.scale[1]);
        let (sin, cos) = self.angle.to_radians().sin_cos();
        [self.at[0] + x * cos - y * sin, self.at[1] + x * sin + y * cos]
    }

    fn size(&self) -> f64 {
        (self.scale[0].abs() + self.scale[1].abs()) / 2.0
    }
}

/// AutoCAD's colour number as RGB; 7 (black/white), 0 and 256 (by block/layer) are
/// the drawing colour.
fn aci(number: i32) -> Option<[u8; 3]> {
    let level = |v: f64| (v * 255.0).round() as u8;
    match number {
        1 => Some([255, 0, 0]),
        2 => Some([255, 255, 0]),
        3 => Some([0, 255, 0]),
        4 => Some([0, 255, 255]),
        5 => Some([0, 0, 255]),
        6 => Some([255, 0, 255]),
        8 => Some([128, 128, 128]),
        9 => Some([192, 192, 192]),
        10..=249 => {
            let hue = f64::from((number - 10) / 10) * 15.0;
            let shade = number % 10;
            let value = [1.0, 1.0, 0.65, 0.65, 0.5, 0.5, 0.3, 0.3, 0.15, 0.15][shade as usize];
            let saturation = if shade % 2 == 0 { 1.0 } else { 0.5 };
            let part = |offset: f64| {
                let k = (offset + hue / 60.0) % 6.0;
                value - value * saturation * k.min(4.0 - k).clamp(0.0, 1.0)
            };
            Some([level(part(5.0)), level(part(3.0)), level(part(1.0))])
        }
        250..=255 => Some([level(0.2 + f64::from(number - 250) * 0.16); 3]),
        _ => None,
    }
}

/// The points of an arc from `from` to `to` degrees (counter-clockwise), at most 10°
/// apart.
fn arc_points(centre: [f64; 2], radius: f64, from: f64, to: f64) -> Vec<[f64; 2]> {
    let mut sweep = to - from;
    while sweep <= 0.0 {
        sweep += 360.0;
    }
    let steps = (sweep / 10.0).ceil().max(1.0) as usize;
    (0..=steps)
        .map(|step| {
            let angle = (from + sweep * step as f64 / steps as f64).to_radians();
            [centre[0] + radius * angle.cos(), centre[1] + radius * angle.sin()]
        })
        .collect()
}

/// A polyline's vertices joined, with bulges drawn as arcs.
fn polyline(vertices: &[([f64; 2], f64)], closed: bool) -> Vec<[[f64; 2]; 2]> {
    let mut lines = Vec::new();
    let count = vertices.len();
    let edges = if closed { count } else { count.saturating_sub(1) };
    for index in 0..edges {
        let (a, bulge) = vertices[index];
        let b = vertices[(index + 1) % count].0;
        if bulge.abs() < 1e-9 {
            lines.push([a, b]);
            continue;
        }
        // The arc through a and b turning 4·atan(bulge), counter-clockwise when positive.
        let turn = 4.0 * bulge.atan();
        let chord = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        if chord < 1e-12 {
            continue;
        }
        let radius = chord / (2.0 * (turn / 2.0).sin()).abs();
        let middle = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
        let rise = radius * (turn / 2.0).cos() * turn.signum();
        let normal = [-(b[1] - a[1]) / chord, (b[0] - a[0]) / chord];
        let centre = [middle[0] + normal[0] * rise, middle[1] + normal[1] * rise];
        let start = (a[1] - centre[1]).atan2(a[0] - centre[0]).to_degrees();
        let end = (b[1] - centre[1]).atan2(b[0] - centre[0]).to_degrees();
        let mut points = if turn > 0.0 { arc_points(centre, radius, start, end) } else { arc_points(centre, radius, end, start) };
        if turn < 0.0 {
            points.reverse();
        }
        lines.extend(points.windows(2).map(|pair| [pair[0], pair[1]]));
    }
    lines
}

/// MTEXT's formatting codes taken out: `\P` is a new line, `{\fArial;…}` and `\H2;`
/// leave only their text.
fn plain_mtext(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('P') => out.push('\n'),
                Some('~') => out.push(' '),
                Some(c @ ('\\' | '{' | '}')) => out.push(c),
                Some('f' | 'F' | 'H' | 'h' | 'C' | 'c' | 'T' | 't' | 'Q' | 'q' | 'W' | 'w' | 'A' | 'a' | 'p') => {
                    for c in chars.by_ref() {
                        if c == ';' {
                            break;
                        }
                    }
                }
                _ => {}
            },
            '{' | '}' => {}
            _ => out.push(c),
        }
    }
    out
}

/// DXF's %%c, %%d and %%p as Ø, ° and ±.
fn plain_text(text: &str) -> String {
    text.replace("%%c", "Ø").replace("%%C", "Ø").replace("%%d", "°").replace("%%D", "°").replace("%%p", "±").replace("%%P", "±")
}

/// Importera DWG/DXF: `unit` is millimetres per drawing unit (1 for mm, 1000 for m);
/// 0 fits the drawing into the frame. Lines, polylines, arcs, circles and texts, with
/// blocks (and dimensions) exploded. Each object's DXF layer is in its `sheet` and its
/// colour, by layer or its own, in `color`.
pub fn import_with(source: &str, unit: f64) -> Result<(Vec<Mark>, usize), &'static str> {
    let lines: Vec<&str> = source.lines().collect();
    if lines.len() % 2 != 0 {
        return Err("DXF-filen har ett ofullständigt gruppkodpar.");
    }
    // Every object of the file, with the section it is in.
    let mut section = "";
    let mut objects: Vec<(&str, Entity)> = Vec::new();
    let mut expect_name = false;
    for pair in lines.chunks_exact(2) {
        let code = pair[0].trim().trim_start_matches('\u{feff}');
        let value = pair[1].trim_end_matches('\r');
        let value_trimmed = value.trim();
        if code == "0" {
            match value_trimmed {
                "SECTION" => expect_name = true,
                "ENDSEC" => section = "",
                "EOF" => {}
                kind => objects.push((section, Entity { kind, codes: Vec::new() })),
            }
        } else if expect_name && code == "2" {
            section = match value_trimmed {
                "ENTITIES" => "ENTITIES",
                "BLOCKS" => "BLOCKS",
                "TABLES" => "TABLES",
                _ => "",
            };
            expect_name = false;
        } else if let (Ok(code), Some((_, entity))) = (code.parse::<i32>(), objects.last_mut()) {
            entity.codes.push((code, if code == 1 || code == 3 { value } else { value_trimmed }));
        }
    }
    if !objects.iter().any(|(section, _)| *section == "ENTITIES") && objects.is_empty() {
        return Err("DXF-filen innehåller inga läsbara linjer eller cirklar.");
    }
    // Layer colours.
    let layers: std::collections::HashMap<String, i32> = objects
        .iter()
        .filter(|(section, entity)| *section == "TABLES" && entity.kind == "LAYER")
        .filter_map(|(_, entity)| Some((entity.text(2)?.to_string(), entity.number(62)? as i32)))
        .collect();
    // Blocks and the objects of the drawing.
    let mut blocks: std::collections::HashMap<String, Block> = std::collections::HashMap::new();
    let mut drawing: Vec<Entity> = Vec::new();
    let mut open_block: Option<(String, Block)> = None;
    for (section, entity) in objects {
        match (section, entity.kind) {
            ("BLOCKS", "BLOCK") => {
                let name = entity.text(2).unwrap_or_default().to_string();
                let base = entity.point(10).unwrap_or([0.0; 2]);
                open_block = Some((name, Block { base, entities: Vec::new() }));
            }
            ("BLOCKS", "ENDBLK") => {
                if let Some((name, block)) = open_block.take() {
                    blocks.insert(name, block);
                }
            }
            ("BLOCKS", _) => {
                if let Some((_, block)) = &mut open_block {
                    block.entities.push(entity);
                }
            }
            ("ENTITIES", _) => drawing.push(entity),
            _ => {}
        }
    }
    // POLYLINE's VERTEX objects follow it until SEQEND.
    fn gather<'a>(entities: &'a [Entity<'a>]) -> Vec<(&'a Entity<'a>, Vec<([f64; 2], f64)>)> {
        let mut out: Vec<(&Entity, Vec<([f64; 2], f64)>)> = Vec::new();
        let mut in_polyline = false;
        for entity in entities {
            match entity.kind {
                "VERTEX" if in_polyline => {
                    if let (Some((_, vertices)), Some(point)) = (out.last_mut(), entity.point(10)) {
                        vertices.push((point, entity.number(42).unwrap_or(0.0)));
                    }
                }
                "SEQEND" => in_polyline = false,
                _ => {
                    in_polyline = entity.kind == "POLYLINE";
                    out.push((entity, Vec::new()));
                }
            }
        }
        out
    }

    let mut found: Vec<(Shape, String, Option<[u8; 3]>)> = Vec::new();
    let mut skipped = 0;
    #[allow(clippy::too_many_arguments)]
    fn walk(
        entities: &[Entity],
        placing: &[Placing],
        inherited: (&str, i32),
        blocks: &std::collections::HashMap<String, Block>,
        layers: &std::collections::HashMap<String, i32>,
        depth: usize,
        found: &mut Vec<(Shape, String, Option<[u8; 3]>)>,
        skipped: &mut usize,
    ) {
        let place = |point: [f64; 2]| placing.iter().rev().fold(point, |point, step| step.apply(point));
        let size: f64 = placing.iter().map(Placing::size).product();
        let turn: f64 = placing.iter().map(|step| step.angle).sum();
        for (entity, vertices) in gather(entities) {
            // Layer 0 and colour 0 (by block) take the inserting object's.
            let layer = match entity.text(8).unwrap_or("0") {
                "0" => inherited.0.to_string(),
                layer => layer.to_string(),
            };
            let number = match entity.number(62).map(|n| n as i32) {
                Some(0) => inherited.1,
                Some(256) | None => layers.get(&layer).copied().unwrap_or(256),
                Some(n) => n,
            };
            let color = aci(number.abs());
            let shape = match entity.kind {
                "LINE" => match (entity.point(10), entity.point(11)) {
                    (Some(a), Some(b)) => Some(Shape::Lines(vec![[place(a), place(b)]])),
                    _ => None,
                },
                "LWPOLYLINE" => {
                    let mut points: Vec<([f64; 2], f64)> = Vec::new();
                    let mut x = None;
                    for &(code, value) in &entity.codes {
                        let value = value.trim().parse::<f64>().ok().filter(|n| n.is_finite());
                        match (code, value) {
                            (10, Some(v)) => x = Some(v),
                            (20, Some(y)) => {
                                if let Some(x) = x.take() {
                                    points.push(([x, y], 0.0));
                                }
                            }
                            (42, Some(bulge)) => {
                                if let Some(last) = points.last_mut() {
                                    last.1 = bulge;
                                }
                            }
                            _ => {}
                        }
                    }
                    let closed = entity.number(70).is_some_and(|flags| flags as i32 & 1 == 1);
                    let lines = polyline(&points, closed);
                    (!lines.is_empty()).then(|| Shape::Lines(lines.into_iter().map(|[a, b]| [place(a), place(b)]).collect()))
                }
                "POLYLINE" => {
                    let closed = entity.number(70).is_some_and(|flags| flags as i32 & 1 == 1);
                    let lines = polyline(&vertices, closed);
                    (!lines.is_empty()).then(|| Shape::Lines(lines.into_iter().map(|[a, b]| [place(a), place(b)]).collect()))
                }
                "ARC" => match (entity.point(10), entity.number(40), entity.number(50), entity.number(51)) {
                    (Some(centre), Some(radius), Some(from), Some(to)) if radius > 0.0 => {
                        let points = arc_points(centre, radius, from, to);
                        Some(Shape::Lines(points.windows(2).map(|pair| [place(pair[0]), place(pair[1])]).collect()))
                    }
                    _ => None,
                },
                "CIRCLE" => match (entity.point(10), entity.number(40)) {
                    (Some(centre), Some(radius)) if radius > 0.0 => Some(Shape::Circle(place(centre), radius * size)),
                    _ => None,
                },
                "TEXT" | "MTEXT" | "ATTRIB" => {
                    let text = if entity.kind == "MTEXT" {
                        let mut joined: String = entity.codes.iter().filter(|(code, _)| *code == 3).map(|(_, value)| *value).collect();
                        joined.push_str(entity.text(1).unwrap_or_default());
                        plain_mtext(&joined)
                    } else {
                        plain_text(entity.text(1).unwrap_or_default())
                    };
                    let angle = if entity.kind == "MTEXT" {
                        entity.number(50).unwrap_or_else(|| entity.number(11).zip(entity.number(21)).map_or(0.0, |(x, y)| y.atan2(x).to_degrees()))
                    } else {
                        entity.number(50).unwrap_or(0.0)
                    };
                    match (entity.point(10), entity.number(40)) {
                        (Some(at), Some(height)) if !text.trim().is_empty() && height > 0.0 => {
                            Some(Shape::Text { at: place(at), height: height * size, angle: angle + turn, text })
                        }
                        _ => None,
                    }
                }
                "INSERT" | "DIMENSION" => {
                    let block = entity.text(2).and_then(|name| blocks.get(name));
                    match block {
                        Some(block) if depth < 8 => {
                            let step = if entity.kind == "DIMENSION" {
                                Placing::NONE
                            } else {
                                Placing {
                                    base: block.base,
                                    scale: [entity.number(41).unwrap_or(1.0), entity.number(42).unwrap_or(1.0)],
                                    angle: entity.number(50).unwrap_or(0.0),
                                    at: entity.point(10).unwrap_or([0.0; 2]),
                                }
                            };
                            let mut deeper = placing.to_vec();
                            deeper.push(step);
                            walk(&block.entities, &deeper, (&layer, number), blocks, layers, depth + 1, found, skipped);
                            // An insert's attributes follow it.
                            continue;
                        }
                        _ => None,
                    }
                }
                _ => None,
            };
            match shape {
                Some(shape) => found.push((shape, layer, color)),
                None => *skipped += 1,
            }
        }
    }
    walk(&drawing, &[], ("0", 256), &blocks, &layers, 0, &mut found, &mut skipped);
    if found.is_empty() {
        return Err("DXF-filen innehåller inga läsbara linjer eller cirklar.");
    }

    // File coordinates to the drawing's: y downwards, in mm, or fitted.
    let (factor, shift) = if unit > 0.0 {
        (unit, [0.0, 0.0])
    } else {
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        let mut grow = |[x, y]: [f64; 2]| {
            min = [min[0].min(x), min[1].min(y)];
            max = [max[0].max(x), max[1].max(y)];
        };
        for (shape, ..) in &found {
            match shape {
                Shape::Lines(lines) => lines.iter().flatten().for_each(|&point| grow(point)),
                Shape::Circle([x, y], r) => {
                    grow([x - r, y - r]);
                    grow([x + r, y + r]);
                }
                Shape::Text { at, .. } => grow(*at),
            }
        }
        let span = (max[0] - min[0]).max(max[1] - min[1]);
        if !span.is_finite() {
            return Err("DXF-koordinaternas omfång är för stort.");
        }
        let scale = 360.0 / span.max(1.0);
        (scale, [40.0 - min[0] * scale, 40.0 + max[1] * scale])
    };
    let map = |[x, y]: [f64; 2]| [(shift[0] + x * factor) as f32, (shift[1] - y * factor) as f32];
    let marks = found
        .into_iter()
        .map(|(shape, layer, color)| {
            let mut mark = match shape {
                Shape::Lines(lines) => {
                    let anchor = map(lines[0][0]);
                    let mut mark = Mark::new(Tool::Path, anchor, anchor);
                    mark.segments = lines
                        .iter()
                        .map(|&[a, b]| {
                            let (a, b) = (map(a), map(b));
                            [[a[0] - anchor[0], a[1] - anchor[1]], [b[0] - anchor[0], b[1] - anchor[1]]]
                        })
                        .collect();
                    mark
                }
                Shape::Circle(centre, radius) => {
                    let [x, y] = map(centre);
                    Mark::new(Tool::Circle, [x, y], [x + (radius * factor) as f32, y])
                }
                Shape::Text { at, height, angle, text } => {
                    let [x, y] = map(at);
                    let height = (height * factor) as f32;
                    let width = text.lines().map(|line| line.chars().count()).max().unwrap_or(0) as f32 * height * 0.6;
                    let mut mark = Mark::new(Tool::Text, [x, y], [x + width, y - height]);
                    mark.text = text;
                    mark.angle = angle.rem_euclid(360.0) as f32;
                    mark
                }
            };
            mark.sheet = layer;
            mark.color = color;
            mark
        })
        .collect();
    Ok((marks, skipped))
}

/// A DXF file fitted into the drawing area.
#[cfg(test)]
pub fn import(source: &str) -> Result<(Vec<Mark>, usize), &'static str> {
    import_with(source, 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exports_circles_and_paths_as_dxf_geometry() {
        let mut path = Mark::new(Tool::Path, [20., 20.], [20., 20.]);
        path.segments.push([[0., 0.], [10., 0.]]);
        let circle = Mark::new(Tool::Circle, [30., 10.], [35., 10.]);
        let (output, skipped) = export(&[path, circle]);
        assert_eq!(skipped, 0);
        let (reopened, skipped) = import(&output).unwrap();
        assert_eq!(skipped, 0);
        assert_eq!(reopened.len(), 2);
        assert!(reopened[0].tool == Tool::Path);
        assert!(reopened[1].tool == Tool::Circle);
        let [[x1, _], [x2, _]] = reopened[0].segments[0];
        assert!(((x2 - x1) / (reopened[1].end[0] - reopened[1].start[0]) - 2.0).abs() < 0.01);
    }

    #[test]
    fn imports_entities_and_reports_skipped_objects() {
        let (marks, skipped) = import(
            "0\nSECTION\n2\nENTITIES\n0\nLINE\n10\n10\n20\n5\n11\n20\n21\n15\n0\nCIRCLE\n0\nENDSEC\n0\nEOF\n",
        ).unwrap();
        assert_eq!(skipped, 1);
        assert_eq!(marks[0].start, [40., 400.]);
        assert_eq!(marks[0].segments, [[[0., 0.], [360., -360.]]]);
    }

    #[test]
    fn imports_layers_blocks_polylines_and_texts_in_mm() {
        let source = [
            "0", "SECTION", "2", "TABLES", "0", "LAYER", "2", "VAGG", "62", "1", "0", "ENDSEC",
            "0", "SECTION", "2", "BLOCKS",
            "0", "BLOCK", "2", "DORR", "10", "0", "20", "0",
            "0", "LINE", "8", "0", "10", "0", "20", "0", "11", "900", "21", "0",
            "0", "ENDBLK",
            "0", "ENDSEC",
            "0", "SECTION", "2", "ENTITIES",
            "0", "LINE", "8", "VAGG", "10", "0", "20", "0", "11", "5000", "21", "0",
            "0", "LWPOLYLINE", "8", "INREDNING", "62", "3", "90", "4", "70", "1",
            "10", "0", "20", "0", "10", "100", "20", "0", "10", "100", "20", "100", "10", "0", "20", "100",
            "0", "ARC", "8", "INREDNING", "10", "0", "20", "0", "40", "50", "50", "0", "51", "90",
            "0", "INSERT", "8", "DORRAR", "2", "DORR", "10", "1000", "20", "2000", "50", "90",
            "0", "TEXT", "8", "0", "10", "10", "20", "20", "40", "250", "1", "Kök %%c50",
            "0", "MTEXT", "8", "0", "10", "0", "20", "0", "40", "100", "1", "{\\fArial;Rad 1}\\PRad 2",
            "0", "SOLID", "8", "0",
            "0", "ENDSEC", "0", "EOF",
        ]
        .join("\n");
        let (marks, skipped) = import_with(&source, 1.0).unwrap();
        assert_eq!(skipped, 1);
        // The wall in mm, y downwards, its colour from its layer.
        assert_eq!((marks[0].tool, marks[0].sheet.as_str(), marks[0].color), (Tool::Path, "VAGG", Some([255, 0, 0])));
        assert_eq!(marks[0].segments, [[[0.0, 0.0], [5000.0, 0.0]]]);
        // A closed polyline has four sides; the quarter arc is drawn in steps.
        assert_eq!((marks[1].segments.len(), marks[1].color), (4, Some([0, 255, 0])));
        assert!(marks[2].segments.len() >= 9);
        // The door block turned 90° at (1000, 2000), on the insert's layer.
        assert_eq!(marks[3].sheet, "DORRAR");
        let [a, b] = marks[3].segments[0];
        let end = [marks[3].start[0] + b[0] - a[0], marks[3].start[1] + b[1] - a[1]];
        assert!((end[0] - 1000.0).abs() < 0.01 && (end[1] + 2900.0).abs() < 0.01, "{end:?}");
        assert_eq!((marks[4].tool, marks[4].text.as_str()), (Tool::Text, "Kök Ø50"));
        assert_eq!(marks[4].start, [10.0, -20.0]);
        assert_eq!(marks[5].text, "Rad 1\nRad 2");
        // Metres: a 5 m wall is 5000 mm.
        let metres = source.replace("5000", "5");
        assert_eq!(import_with(&metres, 1000.0).unwrap().0[0].segments, [[[0.0, 0.0], [5000.0, 0.0]]]);
    }

    #[test]
    fn colours_are_kept_when_asked() {
        let mut path = Mark::new(Tool::Path, [0., 0.], [0., 0.]);
        path.segments.push([[0., 0.], [10., 0.]]);
        path.color = Some([250, 10, 10]);
        let (kept, _) = export_with(std::slice::from_ref(&path), 1.0, false, true);
        assert!(kept.contains("8\n0\n62\n1\n10\n"), "{kept}");
        assert_eq!(import_with(&kept, 1.0).unwrap().0[0].color, Some([255, 0, 0]));
        let (black, _) = export_with(&[path], 1.0, false, false);
        assert!(!black.contains("\n62\n"));
    }

    #[test]
    fn texts_go_out_and_come_back() {
        let mut text = Mark::new(Tool::Text, [10.0, -20.0], [40.0, -25.0]);
        text.text = "Hall".into();
        let (output, skipped) = export(&[text]);
        assert_eq!(skipped, 0);
        let (marks, _) = import_with(&output, 1.0).unwrap();
        assert_eq!((marks[0].text.as_str(), marks[0].start), ("Hall", [10.0, -20.0]));
    }
}

