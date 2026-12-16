//! Infoga allmän apparat (APPARAT / APPARATH): a black box with connections on any
//! of its four sides, the connection look, the name, describing texts and a
//! contact mirror, as in EasyEL's dialog.

/// Which way the connection numbers sit.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TextAngle {
    Horizontal,
    /// Mot mitten: inside the box.
    Inward,
    /// Utsidan (IEC): beside the connection, outside the box.
    Outward,
}

impl TextAngle {
    pub const ALL: [(Self, &'static str); 3] =
        [(Self::Horizontal, "Horisontell"), (Self::Inward, "Mot mitten"), (Self::Outward, "Utsidan (IEC)")];
}

/// Where the name goes: one of the four sides or the middle.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Side {
    Top,
    Left,
    Centre,
    Right,
    Bottom,
}

/// The five connection looks of the dialog: dot, plain, tick, terminal, open circle.
pub const CONNECTIONS: [&str; 5] = ["Punkt", "Linje", "Streck", "Plint", "Ring"];

/// Mellanrum: Gles (10,0 mm) or Tät (5,0 mm) between connections.
pub const SPACINGS: [(&str, f32); 2] = [("Gles (10,0mm)", 20.0), ("Tät (5,0mm)", 10.0)];

#[derive(Clone, PartialEq, Debug)]
pub struct Apparatus {
    /// Connections at the top, left, right and bottom.
    pub counts: [u32; 4],
    pub text_angle: TextAngle,
    pub connection: usize,
    pub describe: bool,
    pub texts: [String; 3],
    pub name: String,
    pub name_at: Side,
    pub numbered: bool,
    /// Fysisk apparat, inner (in the cabinet) or outer: given material in FastEL.
    pub physical: bool,
    pub inner: bool,
    pub mirror: bool,
    pub spacing: usize,
}

impl Apparatus {
    pub fn new(horizontal: bool) -> Self {
        Self {
            counts: if horizontal { [0, 3, 3, 0] } else { [3, 0, 0, 3] },
            text_angle: TextAngle::Horizontal,
            connection: 0,
            describe: true,
            texts: ["ALLMÄN".into(), "APPARAT".into(), String::new()],
            name: "B1".into(),
            name_at: Side::Left,
            numbered: true,
            physical: false,
            inner: true,
            mirror: true,
            spacing: 0,
        }
    }
}

/// A text of the drawing: lower left corner, height and the text.
#[derive(Clone, PartialEq, Debug)]
pub struct Text {
    pub at: [f32; 2],
    pub height: f32,
    pub text: String,
}

#[derive(Default, Debug)]
pub struct Drawing {
    pub segments: Vec<[[f32; 2]; 2]>,
    pub fills: Vec<Vec<[f32; 2]>>,
    pub texts: Vec<Text>,
    /// The name's text, kept apart so that it becomes the symbol's name.
    pub name: Option<Text>,
}

const LEAD: f32 = 10.0;
const NUMBER: f32 = 6.0;

fn circle(centre: [f32; 2], radius: f32) -> Vec<[f32; 2]> {
    (0..12)
        .map(|step| {
            let angle = step as f32 * std::f32::consts::TAU / 12.0;
            [centre[0] + radius * angle.cos(), centre[1] + radius * angle.sin()]
        })
        .collect()
}

fn text_width(text: &str, height: f32) -> f32 {
    text.chars().count() as f32 * height * 0.6
}

/// One connection of `look` from `from` (on the box) outward along `out` (unit vector).
pub fn connection(drawing: &mut Drawing, look: usize, from: [f32; 2], out: [f32; 2]) {
    let tip = [from[0] + out[0] * LEAD, from[1] + out[1] * LEAD];
    let across = [-out[1], out[0]];
    let mid = [from[0] + out[0] * LEAD * 0.5, from[1] + out[1] * LEAD * 0.5];
    let tick = |half: f32| [[mid[0] - across[0] * half, mid[1] - across[1] * half], [mid[0] + across[0] * half, mid[1] + across[1] * half]];
    match look {
        // Punkt: the connection point on the box edge.
        0 => {
            drawing.segments.push([from, tip]);
            drawing.fills.push(circle(from, 1.5));
        }
        1 => drawing.segments.push([from, tip]),
        // Streck: a short tick across the lead.
        2 => drawing.segments.extend([[from, tip], tick(2.5)]),
        // Plint: a terminal bar across the lead with a dot.
        3 => {
            drawing.segments.extend([[from, tip], tick(3.0)]);
            drawing.fills.push(circle(mid, 1.5));
        }
        // Ring: an open circle at the tip.
        _ => {
            let radius = 2.0;
            drawing.segments.push([from, [tip[0] - out[0] * radius, tip[1] - out[1] * radius]]);
            let ring = circle(tip, radius);
            for (index, point) in ring.iter().enumerate() {
                drawing.segments.push([*point, ring[(index + 1) % ring.len()]]);
            }
        }
    }
}

/// The whole apparatus with its top left corner at the origin (y grows downward).
pub fn draw(apparatus: &Apparatus) -> Drawing {
    let step = SPACINGS[apparatus.spacing.min(SPACINGS.len() - 1)].1;
    let [top, left, right, bottom] = apparatus.counts.map(|count| count.min(40) as f32);
    let w = ((top.max(bottom) + 1.0) * step).max(2.0 * step);
    let h = ((left.max(right) + 1.0) * step).max(2.0 * step);
    let mut drawing = Drawing::default();
    drawing.segments.extend([[[0.0, 0.0], [w, 0.0]], [[w, 0.0], [w, h]], [[w, h], [0.0, h]], [[0.0, h], [0.0, 0.0]]]);
    let mut number = 1;
    // Numbered like the dialog's preview: top, left, right, then bottom.
    let sides: [(u32, [f32; 2], [f32; 2], [f32; 2]); 4] = [
        (apparatus.counts[0], [0.0, 0.0], [step, 0.0], [0.0, -1.0]),
        (apparatus.counts[1], [0.0, 0.0], [0.0, step], [-1.0, 0.0]),
        (apparatus.counts[2], [w, 0.0], [0.0, step], [1.0, 0.0]),
        (apparatus.counts[3], [0.0, h], [step, 0.0], [0.0, 1.0]),
    ];
    for (count, origin, along, out) in sides {
        for index in 0..count.min(40) {
            let k = index as f32 + 1.0;
            let from = [origin[0] + along[0] * k, origin[1] + along[1] * k];
            connection(&mut drawing, apparatus.connection, from, out);
            if apparatus.numbered {
                let text = number.to_string();
                let width = text_width(&text, NUMBER);
                let vertical = out[0] == 0.0;
                let at = match (apparatus.text_angle, vertical) {
                    // Beside the lead, just outside the box.
                    (TextAngle::Horizontal, true) => {
                        [from[0] + 1.5, if out[1] < 0.0 { from[1] - 2.0 } else { from[1] + NUMBER + 2.0 }]
                    }
                    // Utsidan: halfway out along the lead.
                    (TextAngle::Outward, true) => [from[0] + 1.5, mid_y(from, out)],
                    (TextAngle::Horizontal | TextAngle::Outward, false) => {
                        [if out[0] < 0.0 { from[0] - width - 2.0 } else { from[0] + 2.0 }, from[1] - 1.5]
                    }
                    // Mot mitten: inside the box, by the connection.
                    (TextAngle::Inward, true) => {
                        [from[0] - width / 2.0, if out[1] < 0.0 { from[1] + NUMBER + 1.5 } else { from[1] - 1.5 }]
                    }
                    (TextAngle::Inward, false) => {
                        [if out[0] < 0.0 { from[0] + 1.5 } else { from[0] - width - 1.5 }, from[1] + NUMBER / 2.0]
                    }
                };
                drawing.texts.push(Text { at, height: NUMBER, text });
            }
            number += 1;
        }
    }
    let name_height = 8.0;
    if !apparatus.name.trim().is_empty() {
        let name = apparatus.name.trim().to_string();
        let width = text_width(&name, name_height);
        let at = match apparatus.name_at {
            Side::Left => [-width - LEAD - 4.0, h / 2.0 + name_height / 2.0],
            Side::Right => [w + LEAD + 4.0, h / 2.0 + name_height / 2.0],
            Side::Top => [w / 2.0 - width / 2.0, -LEAD - 8.0],
            Side::Bottom => [w / 2.0 - width / 2.0, h + LEAD + name_height + 8.0],
            Side::Centre => [w / 2.0 - width / 2.0, h / 2.0 + name_height / 2.0],
        };
        drawing.name = Some(Text { at, height: name_height, text: name });
    }
    let mut below = h + LEAD + 12.0 + if apparatus.name_at == Side::Bottom { name_height + 8.0 } else { 0.0 };
    if apparatus.describe {
        for text in apparatus.texts.iter().map(|text| text.trim()).filter(|text| !text.is_empty()) {
            below += name_height;
            drawing.texts.push(Text { at: [w / 2.0 - text_width(text, name_height) / 2.0, below], height: name_height, text: text.into() });
            below += 2.0;
        }
    }
    if apparatus.mirror {
        // Kontaktspegel: one closing contact 13-14, below the texts.
        let y = below + 14.0;
        let x = w / 2.0 - 8.0;
        drawing.segments.extend([[[x, y], [x + 5.0, y]], [[x + 5.0, y], [x + 11.0, y - 3.5]], [[x + 11.0, y], [x + 16.0, y]]]);
        drawing.texts.push(Text { at: [x - text_width("13", NUMBER) - 2.0, y + NUMBER / 2.0], height: NUMBER, text: "13".into() });
        drawing.texts.push(Text { at: [x + 18.0, y + NUMBER / 2.0], height: NUMBER, text: "14".into() });
    }
    drawing
}

fn mid_y(from: [f32; 2], out: [f32; 2]) -> f32 {
    from[1] + out[1] * LEAD * 0.5 + NUMBER * 0.5
}

/// The contacts of a kontaktorspegel row.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ContactKind {
    None,
    /// Huvudkontakt: 1-2, 3-4, 5-6 (7-8).
    Main,
    Closing,
    Opening,
    /// Växlande: common, opening and closing.
    Changeover,
    DelayOn,
    DelayOff,
}

/// The columns of the Snabbval dialog; groups 4x-8x have only the first four.
pub const CONTACT_KINDS: [(ContactKind, &str); 6] = [
    (ContactKind::None, "Ingen"),
    (ContactKind::Closing, "Slutande"),
    (ContactKind::Opening, "Brytande"),
    (ContactKind::Changeover, "Växlande"),
    (ContactKind::DelayOn, "Fördröjt tillslag"),
    (ContactKind::DelayOff, "Fördröjt frånslag"),
];

/// One row of the mirror, as the Allmän dialog shows it.
#[derive(Clone, PartialEq, Debug)]
pub struct MirrorRow {
    pub kind: ContactKind,
    pub common: String,
    pub opening: String,
    pub closing: String,
}

/// Skapa kontaktorspegel (snabbval): main contacts and up to eight contact groups.
#[derive(Clone, PartialEq, Debug)]
pub struct QuickMirror {
    pub main: bool,
    pub four_main: bool,
    pub groups: [ContactKind; 8],
}

impl Default for QuickMirror {
    fn default() -> Self {
        let mut groups = [ContactKind::None; 8];
        groups[0] = ContactKind::Closing;
        groups[1] = ContactKind::Opening;
        Self { main: true, four_main: false, groups }
    }
}

impl QuickMirror {
    /// The rows with EasyEL's numbering: closing x3-x4, opening x1-x2, changeover
    /// x1 (common), x2 and x4, delayed x7-x8 (tillslag) and x5-x6 (frånslag).
    pub fn rows(&self) -> Vec<MirrorRow> {
        let mut rows = Vec::new();
        let row = |kind, common: String, opening: String, closing: String| MirrorRow { kind, common, opening, closing };
        if self.main {
            for pair in 0..if self.four_main { 4 } else { 3 } {
                rows.push(row(ContactKind::Main, (pair * 2 + 1).to_string(), String::new(), (pair * 2 + 2).to_string()));
            }
        }
        for (group, kind) in self.groups.iter().enumerate() {
            let n = group + 1;
            let number = |last: usize| format!("{n}{last}");
            rows.push(match kind {
                ContactKind::None | ContactKind::Main => continue,
                ContactKind::Closing => row(*kind, number(3), String::new(), number(4)),
                ContactKind::Opening => row(*kind, number(1), number(2), String::new()),
                ContactKind::Changeover => row(*kind, number(1), number(2), number(4)),
                ContactKind::DelayOn => row(*kind, number(7), String::new(), number(8)),
                ContactKind::DelayOff => row(*kind, number(5), number(6), String::new()),
            });
        }
        rows
    }
}

/// Row pitch and text height of the mirrors in EasyEL's contactor symbols.
pub const MIRROR_PITCH: f32 = 5.0 / 6.0;
const MIRROR_TEXT: f32 = 2.5 / 6.0;

/// The mirror with its first row's line at y = 0 and the contacts centred on x = 0,
/// in the units of the library's contactor symbols.
pub fn mirror(rows: &[MirrorRow]) -> (Vec<[[f32; 2]; 2]>, Vec<Text>) {
    let mut segments = Vec::new();
    let mut texts = Vec::new();
    let (lead, gap) = (2.0 / 3.0, 1.0 / 3.0);
    for (index, row) in rows.iter().enumerate() {
        let y = index as f32 * MIRROR_PITCH;
        if row.kind == ContactKind::None {
            continue;
        }
        segments.push([[-lead, y], [-gap, y]]);
        segments.push([[gap, y], [lead, y]]);
        match row.kind {
            ContactKind::Opening | ContactKind::DelayOff => {
                segments.push([[-gap, y], [gap + 0.07, y + 0.2]]);
                segments.push([[gap, y], [gap, y + 0.25]]);
            }
            _ => segments.push([[gap, y], [-gap, y + 0.2]]),
        }
        match row.kind {
            ContactKind::Main => {
                // The arc of a main contact at the fixed end.
                segments.push([[-gap, y], [-gap + 0.06, y - 0.08]]);
                segments.push([[-gap + 0.06, y - 0.08], [-gap + 0.14, y - 0.08]]);
            }
            ContactKind::Changeover => segments.push([[gap, y + 0.3], [lead, y + 0.3]]),
            ContactKind::DelayOn | ContactKind::DelayOff => {
                // The delay's half circle on the blade.
                let mid = [0.0, y + 0.1];
                segments.push([[mid[0] - 0.08, mid[1] + 0.12], [mid[0], mid[1] + 0.2]]);
                segments.push([[mid[0], mid[1] + 0.2], [mid[0] + 0.08, mid[1] + 0.12]]);
            }
            _ => {}
        }
        let number = |text: &str, x: f32, y: f32| Text { at: [x, y], height: MIRROR_TEXT, text: text.into() };
        texts.push(number(&row.common, -0.733, y));
        match row.kind {
            ContactKind::Changeover => {
                texts.push(number(&row.opening, 0.733, y));
                texts.push(number(&row.closing, 0.733, y + 0.3 + MIRROR_TEXT));
            }
            ContactKind::Opening | ContactKind::DelayOff => texts.push(number(&row.opening, 0.733, y)),
            _ => texts.push(number(&row.closing, 0.733, y)),
        }
    }
    texts.retain(|text| !text.text.trim().is_empty());
    (segments, texts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirrors_are_numbered_like_easyel() {
        let quick = QuickMirror::default();
        let numbers: Vec<(String, String, String)> =
            quick.rows().into_iter().map(|row| (row.common, row.opening, row.closing)).collect();
        let pairs: Vec<String> = numbers.iter().map(|(a, b, c)| format!("{a}-{b}{c}")).collect();
        assert_eq!(pairs, ["1-2", "3-4", "5-6", "13-14", "21-22"]);
        let mut quick = QuickMirror { main: true, four_main: true, ..QuickMirror::default() };
        quick.groups[2] = ContactKind::Changeover;
        quick.groups[3] = ContactKind::DelayOn;
        let rows = quick.rows();
        assert_eq!(rows.len(), 4 + 4);
        assert_eq!((rows[6].common.as_str(), rows[6].opening.as_str(), rows[6].closing.as_str()), ("31", "32", "34"));
        assert_eq!((rows[7].common.as_str(), rows[7].closing.as_str()), ("47", "48"));
        let (segments, texts) = mirror(&rows);
        assert_eq!(texts.len(), 8 * 2 + 1);
        assert!(segments.len() >= 8 * 3);
        assert_eq!(texts.last().unwrap().at[1], 7.0 * MIRROR_PITCH);
    }

    #[test]
    fn a_box_with_connections_on_every_side() {
        let mut apparatus = Apparatus::new(false);
        apparatus.counts = [3, 1, 2, 3];
        let drawing = draw(&apparatus);
        // Four box sides, nine leads, the contact mirror's three, nine dots.
        assert_eq!(drawing.segments.len(), 4 + 9 + 3);
        assert_eq!(drawing.fills.len(), 9);
        let numbers: Vec<&str> = drawing.texts.iter().take(9).map(|text| text.text.as_str()).collect();
        assert_eq!(numbers, ["1", "2", "3", "4", "5", "6", "7", "8", "9"]);
        assert_eq!(drawing.name.as_ref().unwrap().text, "B1");
        assert!(drawing.name.as_ref().unwrap().at[0] < 0.0, "the name stands to the left");
        assert!(drawing.texts.iter().any(|text| text.text == "APPARAT"));
        assert!(drawing.texts.iter().any(|text| text.text == "14"));
        // Unnumbered, plain, no texts or mirror: only the box and its leads.
        apparatus.numbered = false;
        apparatus.connection = 1;
        apparatus.describe = false;
        apparatus.mirror = false;
        let drawing = draw(&apparatus);
        assert_eq!((drawing.segments.len(), drawing.fills.len(), drawing.texts.len()), (4 + 9, 0, 0));
        // Tät halves the box.
        apparatus.spacing = 1;
        assert_eq!(draw(&apparatus).segments[0][1][0], 40.0);
    }
}
