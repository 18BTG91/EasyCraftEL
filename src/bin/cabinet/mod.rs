//! Skåplayout (SKAP / SKAPNORM): an apparatus cabinet with its mounting plate, cable
//! ducts along the edges, extra ducts across it and room for the terminals, as
//! EasyEL's dialog draws it; and Apparatboxar (APPARATBOXDLG) to put in it.
//! Sizes are in millimetres; `scale` turns them into drawing units.

use eframe::egui::Pos2;
use serde::{Deserialize, Serialize};

/// Where the common terminals (Allmänna plintar) go on the mounting plate.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Terminals {
    None,
    Top,
    Bottom,
    Left,
    Right,
}

impl Terminals {
    pub const ALL: [(Self, &str); 5] = [
        (Self::None, "Ingen"),
        (Self::Top, "Plint Uppe"),
        (Self::Bottom, "Plint Nere"),
        (Self::Left, "Plint Vänster"),
        (Self::Right, "Plint Höger"),
    ];
}

/// Which part of the width an extra duct takes.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Span {
    Full,
    Left,
    Right,
}

/// Extra kabelkanal: `gap` below the duct above it, `height` high, `length` long
/// unless it runs the whole way.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct ExtraDuct {
    pub gap: f32,
    pub height: f32,
    pub length: f32,
    pub span: Span,
}

impl ExtraDuct {
    pub fn describe(&self, index: usize) -> String {
        let span = match self.span {
            Span::Full => "Hel",
            Span::Left => "Vänster",
            Span::Right => "Höger",
        };
        format!("{index}  mellanrum {}  Höjd {}  Längd {}  {span}", self.gap, self.height, self.length)
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Cabinet {
    pub height: f32,
    pub width: f32,
    /// Plac.: the cabinet's top left corner in the drawing.
    pub at: [f32; 2],
    pub front: bool,
    /// Monteringsplåt mindre än skåp: how much smaller the plate is (height, width).
    pub plate: [f32; 2],
    /// Kabelkanaler: duct widths at the top, left, right and bottom.
    pub ducts: [f32; 4],
    /// Indrag från kant: how far in from the plate's edge each duct lies.
    pub insets: [f32; 4],
    pub terminals: Terminals,
    /// Plats: room kept for the terminals.
    pub room: f32,
    pub extra: Vec<ExtraDuct>,
    pub scale: f32,
}

impl Default for Cabinet {
    fn default() -> Self {
        Self {
            height: 800.0,
            width: 600.0,
            at: [50.0, 240.0],
            front: true,
            plate: [80.0, 80.0],
            ducts: [40.0; 4],
            insets: [0.0; 4],
            terminals: Terminals::Bottom,
            room: 200.0,
            extra: vec![ExtraDuct { gap: 120.0, height: 40.0, length: 400.0, span: Span::Full }],
            scale: 0.1,
        }
    }
}

/// Normcentral (SKAPNORM): a distribution board of DIN-rail rows, written as
/// EasyEL's "rader * moduler + rader * moduler", e.g. 3*13 or 2*18+1*12.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Normcentral {
    pub modules: String,
    /// Ungefärliga mått (from the modules) or Fast mått (width × height).
    pub approximate: bool,
    pub size: [f32; 2],
    pub arrows: bool,
    /// C-C för DIN-skenor.
    pub rail_pitch: f32,
    /// Avstånd från topp / sida, when given; otherwise the rails are centred.
    pub top: Option<f32>,
    pub side: Option<f32>,
    pub scale: f32,
    pub door_left: bool,
    pub door_right: bool,
    pub at: [f32; 2],
}

impl Default for Normcentral {
    fn default() -> Self {
        Self {
            modules: "3*13".into(),
            approximate: true,
            size: [300.0, 550.0],
            arrows: true,
            rail_pitch: 125.0,
            top: None,
            side: None,
            scale: 10.0,
            door_left: false,
            door_right: false,
            at: [50.0, 240.0],
        }
    }
}

/// A DIN module is 17.5 mm; the slot for a row is 45 mm high.
pub const MODULE_WIDTH: f32 = 17.5;
const SLOT_HEIGHT: f32 = 45.0;

impl Normcentral {
    /// The modules of each rail, top first; None when the text does not read.
    pub fn rails(&self) -> Option<Vec<u32>> {
        let mut rails = Vec::new();
        for part in self.modules.split('+') {
            let part = part.trim();
            let (rows, modules) = match part.split_once(['*', 'x', 'X']) {
                Some((rows, modules)) => (rows.trim().parse::<u32>().ok()?, modules.trim().parse::<u32>().ok()?),
                None => (1, part.parse::<u32>().ok()?),
            };
            if rows == 0 || modules == 0 || rows > 20 {
                return None;
            }
            rails.extend(std::iter::repeat_n(modules, rows as usize));
        }
        (!rails.is_empty()).then_some(rails)
    }

    /// Width and height in mm: the fixed size, or rounded up to 50 mm around the rails.
    pub fn outer(&self) -> [f32; 2] {
        if !self.approximate {
            return self.size;
        }
        let rails = self.rails().unwrap_or_default();
        let widest = rails.iter().copied().max().unwrap_or(1) as f32 * MODULE_WIDTH;
        let up = |value: f32| (value / 50.0).ceil() * 50.0;
        [up(widest + 100.0), up(rails.len().max(1) as f32 * self.rail_pitch + 100.0)]
    }

    /// The board, its slots and hinge marks for the doors, in drawing units.
    pub fn lines(&self) -> Vec<[[f32; 2]; 2]> {
        let [w, h] = self.outer();
        let k = 1.0 / self.scale.max(0.001);
        let at = |x: f32, y: f32| [self.at[0] + x * k, self.at[1] + y * k];
        let mut lines = Vec::new();
        let rect = |x0: f32, y0: f32, x1: f32, y1: f32, lines: &mut Vec<[[f32; 2]; 2]>| {
            lines.extend([
                [at(x0, y0), at(x1, y0)],
                [at(x1, y0), at(x1, y1)],
                [at(x1, y1), at(x0, y1)],
                [at(x0, y1), at(x0, y0)],
            ]);
        };
        rect(0.0, 0.0, w, h, &mut lines);
        let rails = self.rails().unwrap_or_default();
        let stack = rails.len().saturating_sub(1) as f32 * self.rail_pitch + SLOT_HEIGHT;
        let first = self.top.unwrap_or((h - stack) / 2.0);
        for (row, modules) in rails.iter().enumerate() {
            let width = *modules as f32 * MODULE_WIDTH;
            let x = self.side.unwrap_or((w - width) / 2.0);
            let y = first + row as f32 * self.rail_pitch;
            rect(x, y, x + width, y + SLOT_HEIGHT, &mut lines);
        }
        for (door, x, out) in [(self.door_left, 0.0, -1.0), (self.door_right, w, 1.0)] {
            if door {
                for y in [h * 0.15, h * 0.85] {
                    lines.push([at(x, y - 20.0), at(x + out * 15.0, y - 20.0)]);
                    lines.push([at(x + out * 15.0, y - 20.0), at(x + out * 15.0, y + 20.0)]);
                    lines.push([at(x + out * 15.0, y + 20.0), at(x, y + 20.0)]);
                }
            }
        }
        lines
    }

    /// Måttpilar for a fixed size: (a, b, where the dimension line goes) in drawing
    /// units, width above and height to the right.
    pub fn dimensions(&self) -> Vec<[[f32; 2]; 3]> {
        if self.approximate || !self.arrows {
            return Vec::new();
        }
        let [w, h] = self.outer();
        let k = 1.0 / self.scale.max(0.001);
        let at = |x: f32, y: f32| [self.at[0] + x * k, self.at[1] + y * k];
        vec![[at(0.0, 0.0), at(w, 0.0), at(0.0, -60.0)], [at(w, 0.0), at(w, h), at(w + 60.0, 0.0)]]
    }
}

type Segment = [Pos2; 2];

fn rect(lines: &mut Vec<Segment>, [x0, y0, x1, y1]: [f32; 4]) {
    let (a, b, c, d) = (Pos2::new(x0, y0), Pos2::new(x1, y0), Pos2::new(x1, y1), Pos2::new(x0, y1));
    lines.extend([[a, b], [b, c], [c, d], [d, a]]);
}

/// A cable duct: its outline hatched across, as EasyEL draws them.
pub fn duct(lines: &mut Vec<Segment>, area: [f32; 4], spacing: f32) {
    let [x0, y0, x1, y1] = area;
    if x1 - x0 <= 0.0 || y1 - y0 <= 0.0 {
        return;
    }
    rect(lines, area);
    let corners = [Pos2::new(x0, y0), Pos2::new(x1, y0), Pos2::new(x1, y1), Pos2::new(x0, y1)];
    lines.extend(crate::geometry::hatch(&corners, spacing, 45.0));
}

/// A terminal row: a strip divided into terminals with an end stop at the left.
fn terminal_row(lines: &mut Vec<Segment>, [x0, y0, x1, y1]: [f32; 4]) {
    let (height, width) = (y1 - y0, x1 - x0);
    let strip = [x0 + height, y0, x1, y1];
    rect(lines, strip);
    let stop = [x0, y0 + height * 0.2, x0 + height * 0.7, y1 - height * 0.2];
    rect(lines, stop);
    let cell = (height * 1.2).max(1.0);
    let mut x = strip[0] + cell;
    while x < x0 + width * 0.5 {
        lines.push([Pos2::new(x, y0), Pos2::new(x, y1)]);
        x += cell;
    }
}

impl Cabinet {
    /// Every line of the cabinet in drawing units.
    pub fn lines(&self) -> Vec<Segment> {
        let (w, h) = (self.width.max(10.0), self.height.max(10.0));
        let mut lines = Vec::new();
        rect(&mut lines, [0.0, 0.0, w, h]);
        let plate = [self.plate[1] / 2.0, self.plate[0] / 2.0, w - self.plate[1] / 2.0, h - self.plate[0] / 2.0];
        rect(&mut lines, plate);
        // The terminals' room comes off the plate; the ducts frame the rest.
        let [mut x0, mut y0, mut x1, mut y1] = plate;
        let room = self.room.max(0.0);
        let band = room * 0.3;
        match self.terminals {
            Terminals::None => {}
            Terminals::Top => {
                terminal_row(&mut lines, [x0 + 10.0, y0 + (room - band) / 2.0, x1 - 10.0, y0 + (room + band) / 2.0]);
                y0 += room;
            }
            Terminals::Bottom => {
                terminal_row(&mut lines, [x0 + 10.0, y1 - (room + band) / 2.0, x1 - 10.0, y1 - (room - band) / 2.0]);
                y1 -= room;
            }
            Terminals::Left => {
                let x = x0 + room / 2.0;
                rect(&mut lines, [x - band / 2.0, y0 + 10.0, x + band / 2.0, y1 - 10.0]);
                x0 += room;
            }
            Terminals::Right => {
                let x = x1 - room / 2.0;
                rect(&mut lines, [x - band / 2.0, y0 + 10.0, x + band / 2.0, y1 - 10.0]);
                x1 -= room;
            }
        }
        let [top, left, right, bottom] = self.ducts;
        let [in_top, in_left, in_right, in_bottom] = self.insets;
        let spacing = 15.0;
        let top_area = [x0, y0 + in_top, x1, y0 + in_top + top];
        let bottom_area = [x0, y1 - in_bottom - bottom, x1, y1 - in_bottom];
        duct(&mut lines, top_area, spacing);
        duct(&mut lines, bottom_area, spacing);
        let (inner_top, inner_bottom) = (top_area[3], bottom_area[1]);
        let left_area = [x0 + in_left, inner_top, x0 + in_left + left, inner_bottom];
        let right_area = [x1 - in_right - right, inner_top, x1 - in_right, inner_bottom];
        duct(&mut lines, left_area, spacing);
        duct(&mut lines, right_area, spacing);
        // Extra ducts across, each below the one above it.
        let (from, to) = (left_area[2], right_area[0]);
        let mut above = inner_top;
        for extra in &self.extra {
            let y = above + extra.gap;
            let (a, b) = match extra.span {
                Span::Full => (from, to),
                Span::Left => (from, (from + extra.length).min(to)),
                Span::Right => ((to - extra.length).max(from), to),
            };
            duct(&mut lines, [a, y, b, y + extra.height], spacing);
            above = y + extra.height;
        }
        if self.front {
            // Rita Front: the door, beside the cabinet.
            let x = -w * 1.2;
            rect(&mut lines, [x, 0.0, x + w, h]);
        }
        let origin = Pos2::from(self.at);
        lines.into_iter().map(|segment| segment.map(|p| origin + p.to_vec2() * self.scale)).collect()
    }
}

/// Apparatboxar: boxes of one size, how many and what the first is called.
#[derive(Clone, PartialEq, Debug)]
pub struct Boxes {
    pub width: f32,
    pub height: f32,
    pub gap: f32,
    pub count: u32,
    pub first: String,
    /// Kombinera till en box: one box named `K1-4`.
    pub combine: bool,
    pub scale: f32,
}

impl Default for Boxes {
    fn default() -> Self {
        Self { width: 35.0, height: 80.0, gap: 0.0, count: 4, first: "K1".into(), combine: false, scale: 0.1 }
    }
}

/// A box placed: its corners (top left, bottom right), its name and whether the
/// name stands on end.
pub struct PlacedBox {
    pub min: Pos2,
    pub max: Pos2,
    pub name: String,
    pub upright: bool,
}

impl Boxes {
    pub fn names(&self) -> Vec<String> {
        let mut names = vec![self.first.clone()];
        for _ in 1..self.count.max(1) {
            let next = crate::texts::increment(names.last().unwrap(), 1);
            names.push(next);
        }
        names
    }

    /// The boxes with their top left corner at `at`.
    pub fn place(&self, at: Pos2) -> Vec<PlacedBox> {
        let (w, h, gap) = (self.width * self.scale, self.height * self.scale, self.gap * self.scale);
        let names = self.names();
        if self.combine && names.len() > 1 {
            // K1-4: the first name and the last one's number.
            let last = names.last().unwrap();
            let digits: String = last.chars().rev().take_while(char::is_ascii_digit).collect::<Vec<_>>().into_iter().rev().collect();
            let total = w * names.len() as f32 + gap * (names.len() - 1) as f32;
            let name = format!("{}-{}", names[0], if digits.is_empty() { last.clone() } else { digits });
            return vec![PlacedBox { min: at, max: at + eframe::egui::Vec2::new(total, h), name, upright: false }];
        }
        names
            .into_iter()
            .enumerate()
            .map(|(index, name)| {
                let x = at.x + index as f32 * (w + gap);
                PlacedBox { min: Pos2::new(x, at.y), max: Pos2::new(x + w, at.y + h), name, upright: true }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normcentral_rows_of_modules() {
        let mut board = Normcentral::default();
        assert_eq!(board.rails(), Some(vec![13, 13, 13]));
        board.modules = "2*18+12".into();
        assert_eq!(board.rails(), Some(vec![18, 18, 12]));
        board.modules = "tre".into();
        assert_eq!(board.rails(), None);
        board.modules = "3*13".into();
        // 13 modules (227.5 mm) + 100 → 350; 3 × 125 + 100 → 500.
        assert_eq!(board.outer(), [350.0, 500.0]);
        board.scale = 1.0;
        board.at = [0.0, 0.0];
        assert_eq!(board.lines().len(), 4 + 3 * 4);
        // Centred slots; with a distance from the top the first slot starts there.
        let first = board.lines()[4];
        assert!((first[0][1] - (500.0 - (250.0 + 45.0)) / 2.0).abs() < 1e-3);
        board.top = Some(130.0);
        board.side = Some(50.0);
        assert_eq!(board.lines()[4][0], [50.0, 130.0]);
        board.door_left = true;
        assert_eq!(board.lines().len(), 4 + 12 + 6);
        assert!(board.dimensions().is_empty(), "no arrows on approximate sizes");
        board.approximate = false;
        assert_eq!(board.outer(), [300.0, 550.0]);
        assert_eq!(board.dimensions().len(), 2);
    }

    #[test]
    fn cabinet_has_plate_ducts_terminals_and_front() {
        let cabinet = Cabinet { scale: 1.0, at: [0.0, 0.0], ..Cabinet::default() };
        let lines = cabinet.lines();
        // The cabinet, its plate and the door.
        let has = |a: Pos2, b: Pos2| lines.iter().any(|&[p, q]| (p == a && q == b) || (p == b && q == a));
        assert!(has(Pos2::new(0.0, 0.0), Pos2::new(600.0, 0.0)));
        assert!(has(Pos2::new(40.0, 40.0), Pos2::new(560.0, 40.0)));
        assert!(has(Pos2::new(-720.0, 0.0), Pos2::new(-120.0, 0.0)));
        // Top duct 40 high along the plate; the bottom duct above the 200 for terminals.
        assert!(has(Pos2::new(40.0, 80.0), Pos2::new(560.0, 80.0)));
        assert!(has(Pos2::new(40.0, 560.0), Pos2::new(560.0, 560.0)));
        // The extra duct 120 below the top duct, between the side ducts.
        assert!(has(Pos2::new(80.0, 200.0), Pos2::new(520.0, 200.0)));
        let small = Cabinet { front: false, extra: Vec::new(), terminals: Terminals::None, ..Cabinet::default() };
        assert!(small.lines().len() < lines.len());
        assert!(small.lines().iter().flatten().all(|p| p.x >= 50.0 && p.x <= 110.0));
    }

    #[test]
    fn boxes_are_named_in_a_row_or_combined() {
        let boxes = Boxes::default();
        let placed = boxes.place(Pos2::ZERO);
        let names: Vec<&str> = placed.iter().map(|b| b.name.as_str()).collect();
        assert_eq!(names, ["K1", "K2", "K3", "K4"]);
        assert_eq!(placed[1].min, Pos2::new(3.5, 0.0));
        let one = Boxes { combine: true, ..Boxes::default() }.place(Pos2::ZERO);
        assert_eq!((one.len(), one[0].name.as_str(), one[0].max), (1, "K1-4", Pos2::new(14.0, 8.0)));
    }
}
