//! Rita ledning: how EasyEL's wires attach to symbols and other wires, follow
//! walls and run in right angles.
use eframe::egui::{Pos2, Rect, Vec2};

/// A symbol a wire can attach to: its outline box and the name shown at the pointer.
pub struct Symbol {
    pub bounds: Rect,
    pub name: String,
    /// Anslutningspunkter reached with Ctrl: the insertion point and a point out
    /// along each line through it (an outlet's sides, a lamp's four arms).
    pub points: Vec<Pos2>,
}

/// With Ctrl: the symbol's connection point nearest `cursor`, within `reach` of
/// the symbol.
pub fn attach_point(symbols: &[Symbol], cursor: Pos2, reach: f32) -> Option<Attach> {
    symbols
        .iter()
        .filter(|symbol| symbol.bounds.distance_to_pos(cursor) <= reach)
        .flat_map(|symbol| symbol.points.iter().map(move |point| (point.distance(cursor), *point, symbol)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, point, symbol)| {
            let towards = cursor - point;
            Attach::Symbol { point, name: symbol.name.clone(), horizontal: towards.x.abs() >= towards.y.abs() }
        })
}

/// A symbol's connection points from its lines (absolute), with `at` its insertion
/// point: `at`, and 60 % of the way out along every line that passes through it.
pub fn connection_points(at: Pos2, segments: &[[Pos2; 2]]) -> Vec<Pos2> {
    let size = segments.iter().flatten().map(|p| p.distance(at)).fold(0.0_f32, f32::max).max(1.0);
    let mut points = vec![at];
    for &[a, b] in segments {
        if closest_on_segment(at, [a, b]).distance(at) > size * 0.02 {
            continue;
        }
        for end in [a, b] {
            if end.distance(at) > size * 0.1 {
                let point = at + (end - at) * 0.6;
                if points.iter().all(|known| known.distance(point) > size * 0.05) {
                    points.push(point);
                }
            }
        }
    }
    points
}

/// What a click would attach the wire to.
#[derive(Clone, Debug, PartialEq)]
pub enum Attach {
    /// The point on the symbol's edge facing the pointer; `horizontal` when that edge
    /// is the left or right one, so the wire goes in horizontally.
    Symbol { point: Pos2, name: String, horizontal: bool },
    /// The nearest point on an existing wire.
    Wire { point: Pos2 },
}

impl Attach {
    pub fn point(&self) -> Pos2 {
        match self {
            Self::Symbol { point, .. } | Self::Wire { point } => *point,
        }
    }

    /// The text EasyEL shows at the pointer.
    pub fn label(&self) -> String {
        match self {
            Self::Symbol { name, .. } => format!("Fäster vid: {name}"),
            Self::Wire { .. } => "Fäster vid: ledning".into(),
        }
    }
}

fn closest_on_segment(point: Pos2, [a, b]: [Pos2; 2]) -> Pos2 {
    let d = b - a;
    let t = ((point - a).dot(d) / d.length_sq().max(f32::EPSILON)).clamp(0.0, 1.0);
    a + d * t
}

/// The point on `rect`'s edge nearest `point`, and whether it is a left or right edge.
fn edge_point(rect: Rect, point: Pos2) -> (Pos2, bool) {
    let clamped = Pos2::new(point.x.clamp(rect.min.x, rect.max.x), point.y.clamp(rect.min.y, rect.max.y));
    let to_edge = [
        (clamped.x - rect.min.x, Pos2::new(rect.min.x, clamped.y), true),
        (rect.max.x - clamped.x, Pos2::new(rect.max.x, clamped.y), true),
        (clamped.y - rect.min.y, Pos2::new(clamped.x, rect.min.y), false),
        (rect.max.y - clamped.y, Pos2::new(clamped.x, rect.max.y), false),
    ];
    let (_, edge, horizontal) = to_edge
        .into_iter()
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .expect("four edges");
    (edge, horizontal)
}

/// The symbol or wire within `reach` of `cursor`; symbols win over wires.
pub fn attach(symbols: &[Symbol], wires: &[[Pos2; 2]], cursor: Pos2, reach: f32) -> Option<Attach> {
    let symbol = symbols
        .iter()
        .map(|symbol| (symbol.bounds.distance_to_pos(cursor), symbol))
        .filter(|(distance, _)| *distance <= reach)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    if let Some((_, symbol)) = symbol {
        let (point, horizontal) = edge_point(symbol.bounds, cursor);
        return Some(Attach::Symbol { point, name: symbol.name.clone(), horizontal });
    }
    wires
        .iter()
        .map(|&wire| closest_on_segment(cursor, wire))
        .map(|point| (point.distance(cursor), point))
        .filter(|(distance, _)| *distance <= reach / 2.0)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, point)| Attach::Wire { point })
}

/// Near a wall: the point `offset` out from it on the pointer's side.
pub fn follow_wall(walls: &[[Pos2; 2]], cursor: Pos2, reach: f32, offset: f32) -> Option<Pos2> {
    let (_, wall, foot) = walls
        .iter()
        .map(|&wall| {
            let foot = closest_on_segment(cursor, wall);
            (foot.distance(cursor), wall, foot)
        })
        .filter(|(distance, _, _)| *distance <= reach)
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
    let along = (wall[1] - wall[0]).normalized();
    if !along.x.is_finite() {
        return None;
    }
    let mut normal = Vec2::new(-along.y, along.x);
    if normal.dot(cursor - foot) < 0.0 {
        normal = -normal;
    }
    Some(foot + normal * offset)
}

/// The corners from `from` to `to` in right angles, `to` included. `enter_horizontal`
/// makes the last piece horizontal (`true`) or vertical (`false`); otherwise the
/// longer direction goes first.
pub fn route(from: Pos2, to: Pos2, enter_horizontal: Option<bool>) -> Vec<Pos2> {
    let (dx, dy) = ((to.x - from.x).abs(), (to.y - from.y).abs());
    if dx < 1e-3 || dy < 1e-3 {
        return vec![to];
    }
    let horizontal_first = match enter_horizontal {
        Some(horizontal) => !horizontal,
        None => dx >= dy,
    };
    let corner = if horizontal_first { Pos2::new(to.x, from.y) } else { Pos2::new(from.x, to.y) };
    vec![corner, to]
}

/// Ledningsmarkering: conductors (with N/PE), a code breaking the wire, or a flag text.
#[derive(Clone, Debug, PartialEq)]
pub struct Marking {
    /// 0 ledare, 1 kodmarkering, 2 flagga.
    pub mode: usize,
    pub conductors: u32,
    pub show_n_pe: bool,
    /// 0 N, 1 PEN, 2 PE, 3 N + PE.
    pub n_pe: usize,
    pub code: String,
    pub flag: String,
    pub size: f32,
}

impl Default for Marking {
    fn default() -> Self {
        Self { mode: 0, conductors: 3, show_n_pe: true, n_pe: 0, code: "00".into(), flag: String::new(), size: 300.0 }
    }
}

/// Ledningar och kablar: EasyEL's code list (new code, old code, description).
pub const CODES: [(&str, &str, &str); 23] = [
    ("B", "00", "Gemensamma system"),
    ("B1", "01", "Gemensamma ledningsnät, allmänt"),
    ("B2", "02", "Gemensamma ledningsnät, säkerhet"),
    ("B3", "03", "Gemensamma ledningsnät, tele- och datakommunikation"),
    ("B4", "08", "Gemensam strömförsörjning"),
    ("C", "10", "Signalering"),
    ("C1", "11", "Entrésignal"),
    ("C2", "12", "Kallelsesignal"),
    ("C3", "18", "Personsökning"),
    ("C4", "", "Upptagetmarkering"),
    ("D", "20", "Styrning, övervakning och indikering"),
    ("D1", "21", "Manövrering"),
    ("D2", "22", "Indikering och mätning"),
    ("D3", "23", "Styrning"),
    ("E", "30", "Telefoni"),
    ("E1", "31", "Telefon"),
    ("E2", "35", "Porttelefon"),
    ("E3", "34 o 38", "Interntelefon"),
    ("F", "40", "Ljud- och bildöverföring"),
    ("F1", "41", "Ljuddistribution"),
    ("F2", "43 o 45", "Antenn, Kabel-TV"),
    ("F3", "44", "Bildöverföring, ITV"),
    ("F4", "46", "Ljudöverföring via magnetfält"),
];

/// The lines of a conductor or flag marking at `at` on a wire running along `along`,
/// and the text with its baseline start, if any. Codes give only their text; the wire
/// is broken around it by the caller (`code_gap`).
pub fn marking_lines(marking: &Marking, at: Pos2, along: Vec2) -> (Vec<[Pos2; 2]>, Option<(Pos2, String)>) {
    let along = along.normalized();
    let up = Vec2::new(along.y, -along.x);
    let up = if up.y > 0.0 { -up } else { up };
    let size = marking.size.max(1.0);
    let slash = (along * 0.5 + up).normalized() * size * 0.6;
    let step = size * 0.25;
    match marking.mode {
        0 => {
            // Phase conductors, then N (dot), PE (tick) or PEN (both).
            let mut kinds: Vec<(bool, bool)> = vec![(false, false); marking.conductors.clamp(1, 12) as usize];
            if marking.show_n_pe {
                match marking.n_pe {
                    0 => kinds.push((true, false)),
                    1 => kinds.push((true, true)),
                    2 => kinds.push((false, true)),
                    _ => kinds.extend([(true, false), (false, true)]),
                }
            }
            let first = at - along * step * (kinds.len() as f32 - 1.0) / 2.0;
            let mut lines = Vec::new();
            for (index, (dot, tick)) in kinds.into_iter().enumerate() {
                let centre = first + along * step * index as f32;
                let (low, high) = (centre - slash / 2.0, centre + slash / 2.0);
                lines.push([low, high]);
                if dot {
                    let radius = size * 0.06;
                    let ring = high + slash.normalized() * radius;
                    for k in 0..8 {
                        let angle = |k: usize| std::f32::consts::TAU * k as f32 / 8.0;
                        lines.push([ring + Vec2::angled(angle(k)) * radius, ring + Vec2::angled(angle(k + 1)) * radius]);
                    }
                }
                if tick {
                    let mid = centre + slash * 0.25;
                    lines.push([mid - along * size * 0.12, mid + along * size * 0.12]);
                }
            }
            (lines, None)
        }
        1 => {
            let width = marking.code.chars().count() as f32 * size * 0.6;
            (Vec::new(), Some((at - along * width / 2.0 + Vec2::new(0.0, size / 2.0), marking.code.clone())))
        }
        _ => {
            // A flag: a short pole from the wire and the text at its top.
            let top = at + up * size * 1.2;
            (vec![[at, top], [top, top + along * size * 0.4]], Some((top + along * size * 0.5, marking.flag.clone())))
        }
    }
}

/// How much of the wire a code marking takes out, either side of where it sits.
pub fn code_gap(marking: &Marking) -> f32 {
    (marking.code.chars().count() as f32 * marking.size * 0.6) / 2.0 + marking.size * 0.3
}

/// Yttre förbindningsschema, Rita plint: the four Tab-switched forms.
pub const TERMINAL_MODES: [&str; 4] = ["Plint", "Plintar kopplingslåda", "Plintar med sydd matningsspänning", "Kabel från kopplingslåda"];
/// Width of one terminal (one grid step).
pub const TERMINAL_CELL: f32 = 20.0;

/// A terminal drawing from its top left corner: lines, and the places of the texts
/// (terminal numbers, then for a plint the X-number, cable number and description).
pub struct TerminalDrawing {
    pub lines: Vec<[Pos2; 2]>,
    pub numbers: Vec<Pos2>,
    /// X-nummer, kabelnummer and beskrivande text, for the plint form.
    pub fields: Option<[Pos2; 3]>,
}

fn boxed(lines: &mut Vec<[Pos2; 2]>, min: Pos2, max: Pos2) {
    let (a, b, c, d) = (min, Pos2::new(max.x, min.y), max, Pos2::new(min.x, max.y));
    lines.extend([[a, b], [b, c], [c, d], [d, a]]);
}

/// Rita plint with `count` conductors in form `mode` (0-3, see TERMINAL_MODES).
pub fn terminal(mode: usize, count: usize) -> TerminalDrawing {
    let count = count.clamp(1, 60);
    let c = TERMINAL_CELL;
    let width = count as f32 * c;
    let centre = |i: usize| i as f32 * c + c / 2.0;
    let mut lines = Vec::new();
    let mut numbers = Vec::new();
    let mut fields = None;
    match mode {
        0 => {
            // The terminal block, its numbers under it, the conductors gathered into
            // the cable and the cable going on down.
            boxed(&mut lines, Pos2::ZERO, Pos2::new(width, 80.0));
            for i in 1..count {
                lines.push([Pos2::new(i as f32 * c, 0.0), Pos2::new(i as f32 * c, 80.0)]);
            }
            for i in 0..count {
                let x = centre(i);
                lines.push([Pos2::new(x, 80.0), Pos2::new(x, 86.0)]);
                numbers.push(Pos2::new(x - 3.0, 96.0));
                lines.push([Pos2::new(x, 98.0), Pos2::new(x, 110.0)]);
            }
            let (left, right, middle) = (centre(0), centre(count - 1), width / 2.0);
            lines.push([Pos2::new(left, 110.0), Pos2::new(right, 110.0)]);
            lines.push([Pos2::new(left, 113.0), Pos2::new(right, 113.0)]);
            lines.push([Pos2::new(middle, 113.0), Pos2::new(middle, 125.0)]);
            // The cable: a box with rounded ends.
            let (half, top, bottom) = ((width / 2.0).max(30.0), 125.0, 140.0);
            let (l, r) = (middle - half, middle + half);
            lines.push([Pos2::new(l + 5.0, top), Pos2::new(r - 5.0, top)]);
            lines.push([Pos2::new(l + 5.0, bottom), Pos2::new(r - 5.0, bottom)]);
            for (end, out) in [(l + 5.0, -5.0), (r - 5.0, 5.0)] {
                lines.push([Pos2::new(end, top), Pos2::new(end + out, top + 4.0)]);
                lines.push([Pos2::new(end + out, top + 4.0), Pos2::new(end + out, bottom - 4.0)]);
                lines.push([Pos2::new(end + out, bottom - 4.0), Pos2::new(end, bottom)]);
            }
            lines.push([Pos2::new(middle, bottom), Pos2::new(middle, 240.0)]);
            fields = Some([Pos2::new(-14.0, 40.0), Pos2::new(middle - 8.0, 136.0), Pos2::new(middle + 6.0, 170.0)]);
        }
        1 | 2 => {
            // The junction box; the conductors' line over it, sewn together in form 2.
            boxed(&mut lines, Pos2::ZERO, Pos2::new(width + c, 60.0));
            for i in 0..count {
                numbers.push(Pos2::new(centre(i) - 3.0, 14.0));
            }
            if mode == 1 {
                lines.push([Pos2::new(0.0, -30.0), Pos2::new(width, -30.0)]);
            } else {
                for i in 0..count {
                    lines.push([Pos2::new(centre(i), 0.0), Pos2::new(centre(i), -30.0)]);
                }
                lines.push([Pos2::new(centre(0), -30.0), Pos2::new(width + 3.0 * c, -30.0)]);
            }
        }
        _ => {
            // Kabel från kopplingslåda: a double bar fed from both ends, the cable down.
            lines.push([Pos2::new(0.0, 0.0), Pos2::new(width, 0.0)]);
            lines.push([Pos2::new(0.0, 3.0), Pos2::new(width, 3.0)]);
            lines.push([Pos2::new(0.0, 0.0), Pos2::new(0.0, -30.0)]);
            lines.push([Pos2::new(width, 0.0), Pos2::new(width, -30.0)]);
            lines.push([Pos2::new(width / 2.0, 3.0), Pos2::new(width / 2.0, 60.0)]);
        }
    }
    TerminalDrawing { lines, numbers, fields }
}

/// Sy plint: the conductor from `a` up to a level over both points and down to `b`;
/// each level higher lies 10 above the last.
pub fn sew(a: Pos2, b: Pos2, level: u32) -> Vec<[Pos2; 2]> {
    let y = a.y.min(b.y) - 10.0 * (level.max(1)) as f32;
    vec![[a, Pos2::new(a.x, y)], [Pos2::new(a.x, y), Pos2::new(b.x, y)], [Pos2::new(b.x, y), b]]
}

/// Skärm: an oval round the conductors from `a` to `b`, with its earth tail.
pub fn shield(a: Pos2, b: Pos2) -> Vec<[Pos2; 2]> {
    let (centre, reach) = (a.lerp(b, 0.5), b - a);
    let length = reach.length();
    if length < 1e-3 {
        return Vec::new();
    }
    let (along, across) = (reach / length, Vec2::new(-reach.y, reach.x) / length);
    let (rx, ry) = (length / 2.0 + 4.0, 6.0);
    let point = |t: f32| {
        let (sin, cos) = t.sin_cos();
        centre + along * (rx * cos) + across * (ry * sin)
    };
    let steps = 32;
    let mut lines: Vec<[Pos2; 2]> = (0..steps)
        .map(|i| {
            let t = |i: usize| i as f32 * std::f32::consts::TAU / steps as f32;
            [point(t(i)), point(t(i + 1))]
        })
        .collect();
    let end = point(0.0);
    lines.push([end, end + along * 8.0 + across * 8.0]);
    lines
}

/// Data om ledning (LMARK in kretsschema): what is written at a group of parallel
/// wires, and how many wires the mark crosses. Sizes are EasyEL's millimetres.
#[derive(Clone, PartialEq, Debug)]
pub struct WireData {
    pub area: Option<String>,
    /// För kablar i skåpet.
    pub color: Option<String>,
    /// För yttre kablar (om ej via plint).
    pub cable: Option<String>,
    pub cores: Option<String>,
    pub kind: Option<String>,
    pub note: Option<String>,
    pub conductors: u32,
    pub spacing: f32,
    pub text_height: f32,
}

impl Default for WireData {
    fn default() -> Self {
        Self {
            area: Some("2,5".into()),
            color: None,
            cable: None,
            cores: None,
            kind: None,
            note: None,
            conductors: 4,
            spacing: 7.5,
            text_height: 2.5,
        }
    }
}

/// The mark across the wires: a line with a slash on each wire, the area above it
/// and the other data below, to the left of the first wire (at the origin; the
/// wires go down, `scale` turns millimetres into drawing units).
pub fn wire_data(data: &WireData, scale: f32) -> (Vec<[[f32; 2]; 2]>, Vec<([f32; 2], f32, String)>) {
    let step = data.spacing * scale;
    let height = data.text_height * scale;
    let count = data.conductors.clamp(1, 24);
    let last = (count - 1) as f32 * step;
    let text = |value: &Option<String>| value.as_deref().map(str::trim).filter(|text| !text.is_empty()).map(str::to_string);
    let above = text(&data.area);
    let below: Vec<String> =
        [&data.color, &data.cable, &data.cores, &data.kind, &data.note].into_iter().filter_map(text).collect();
    let below = (!below.is_empty()).then(|| below.join(" "));
    let longest = above.iter().chain(&below).map(|text| text.chars().count()).max().unwrap_or(0) as f32;
    let left = -(longest * height * 0.6 + step * 0.6);
    let mut lines = vec![[[left, 0.0], [last + step * 0.4, 0.0]]];
    for wire in 0..count {
        let x = wire as f32 * step;
        lines.push([[x - step * 0.25, step * 0.25], [x + step * 0.25, -step * 0.25]]);
    }
    let mut texts = Vec::new();
    if let Some(area) = above {
        texts.push(([left, -height * 0.4], height, area));
    }
    if let Some(rest) = below {
        texts.push(([left, height * 1.4], height, rest));
    }
    (lines, texts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_data_crosses_the_wires() {
        let data = WireData::default();
        let (lines, texts) = wire_data(&data, 1.0);
        // The line and four slashes, 7.5 mm apart.
        assert_eq!(lines.len(), 1 + 4);
        assert_eq!(lines[4][0][0], 3.0 * 7.5 - 7.5 * 0.25);
        assert_eq!(texts.len(), 1);
        assert_eq!(texts[0].2, "2,5");
        assert!(texts[0].0[0] < 0.0, "left of the first wire");
        let data = WireData { cable: Some("W1".into()), cores: Some("3".into()), conductors: 3, ..WireData::default() };
        let (lines, texts) = wire_data(&data, 1.0);
        assert_eq!(lines.len(), 1 + 3);
        assert_eq!(texts[1].2, "W1 3");
    }

    fn p(x: f32, y: f32) -> Pos2 {
        Pos2::new(x, y)
    }

    #[test]
    fn wires_attach_follow_walls_and_turn_square() {
        let symbols = [Symbol { bounds: Rect::from_min_max(p(100., 100.), p(140., 140.)), name: "Uttag".into(), points: Vec::new() }];
        let wires = [[p(0., 300.), p(400., 300.)]];
        // Left of the symbol: its left edge, entered horizontally.
        let found = attach(&symbols, &wires, p(80., 120.), 30.0).unwrap();
        assert_eq!(found, Attach::Symbol { point: p(100., 120.), name: "Uttag".into(), horizontal: true });
        assert_eq!(found.label(), "Fäster vid: Uttag");
        // Near the wire only.
        assert_eq!(attach(&symbols, &wires, p(50., 290.), 30.0), Some(Attach::Wire { point: p(50., 300.) }));
        assert_eq!(attach(&symbols, &wires, p(50., 200.), 30.0), None);
        // A wall along y = 0: the wire runs 100 out on the pointer's side.
        let walls = [[p(0., 0.), p(1000., 0.)]];
        assert_eq!(follow_wall(&walls, p(500., -40.), 200.0, 100.0), Some(p(500., -100.)));
        assert_eq!(follow_wall(&walls, p(500., 400.), 200.0, 100.0), None);
        // Right angles; going into a left edge ends horizontally.
        assert_eq!(route(p(0., 0.), p(50., 0.), None), vec![p(50., 0.)]);
        assert_eq!(route(p(0., 0.), p(100., 40.), None), vec![p(100., 0.), p(100., 40.)]);
        assert_eq!(route(p(0., 0.), p(100., 40.), Some(true)), vec![p(0., 40.), p(100., 40.)]);
        // Three phases and N: four slashes and the N's dot.
        let (lines, text) = marking_lines(&Marking::default(), p(0., 0.), Vec2::X);
        assert_eq!((lines.len(), text), (4 + 8, None));
        let pe = Marking { n_pe: 3, ..Marking::default() };
        assert_eq!(marking_lines(&pe, p(0., 0.), Vec2::X).0.len(), 5 + 8 + 1);
        let code = Marking { mode: 1, code: "E1".into(), ..Marking::default() };
        assert_eq!(marking_lines(&code, p(0., 0.), Vec2::X).1.map(|(_, text)| text), Some("E1".into()));
        assert!((code_gap(&code) - 270.0).abs() < 0.01);
    }

    #[test]
    fn terminals_sewing_and_shields() {
        let plint = terminal(0, 4);
        assert_eq!(plint.numbers.len(), 4);
        assert!(plint.fields.is_some());
        assert!(plint.lines.contains(&[Pos2::new(20.0, 0.0), Pos2::new(20.0, 80.0)]));
        let sewn = terminal(2, 3);
        assert!(sewn.lines.iter().filter(|[a, b]| a.y == 0.0 && b.y == -30.0).count() == 3);
        assert!(terminal(3, 5).fields.is_none());
        let bracket = sew(Pos2::new(0.0, 0.0), Pos2::new(40.0, 0.0), 2);
        assert_eq!(bracket[1], [Pos2::new(0.0, -20.0), Pos2::new(40.0, -20.0)]);
        let oval = shield(Pos2::new(0.0, 0.0), Pos2::new(40.0, 0.0));
        assert!(oval.iter().flatten().any(|p| (p.x - 44.0).abs() < 0.01));
    }
}

#[cfg(test)]
#[test]
fn ctrl_reaches_more_connection_points() {
    let p = Pos2::new;
    // An outlet: its base line through the insertion point, and a stub up.
    let outlet = [[p(80., 100.), p(120., 100.)], [p(100., 100.), p(100., 80.)]];
    let points = connection_points(p(100., 100.), &outlet);
    assert_eq!(points, vec![p(100., 100.), p(88., 100.), p(112., 100.), p(100., 88.)]);
    // A lamp: a cross through the centre gives four arms.
    let lamp = [[p(-10., -10.), p(10., 10.)], [p(-10., 10.), p(10., -10.)]];
    assert_eq!(connection_points(p(0., 0.), &lamp).len(), 5);
    let symbols = [Symbol { bounds: Rect::from_min_max(p(80., 80.), p(120., 100.)), name: "Uttag".into(), points }];
    let found = attach_point(&symbols, p(115., 105.), 20.0).unwrap();
    assert_eq!(found.point(), p(112., 100.));
}
