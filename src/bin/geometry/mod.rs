//! Drawing objects as plain geometry in drawing coordinates (y grows downwards):
//! used by the object snaps (PLås), the transforms in the Ändra menu and PDF output.
pub mod construct;

use super::{Mark, Tool};
use eframe::egui::{Pos2, Rect, Vec2};

#[derive(Default)]
pub struct Shapes<'a> {
    pub segments: Vec<[Pos2; 2]>,
    pub circles: Vec<(Pos2, f32)>,
    /// Baseline start, height, text (lines separated by `\n`).
    pub texts: Vec<(Pos2, f32, String)>,
    /// A Text object's rotation (degrees, counter-clockwise), for its own text: the first.
    pub text_angle: f32,
    pub fills: Vec<Vec<Pos2>>,
    /// Maskera område (RAMHIDEBOX): areas in the background colour that hide what is under them.
    pub masks: Vec<Vec<Pos2>>,
    /// Picture rectangle and its BMP file.
    pub images: Vec<(Rect, &'a [u8])>,
    /// Line style of the segments and circles: "", "dash", "center" or "stam" (thick wire).
    pub style: &'a str,
    /// Ändra färg på allt: the object's own colour.
    pub color: Option<[u8; 3]>,
    /// Pennbredd in drawing units; 0 for the standard line.
    pub pen: f32,
}

impl Shapes<'_> {
    pub fn bounds(&self) -> Option<Rect> {
        let mut points: Vec<Pos2> = self.segments.iter().flatten().copied().collect();
        for &(centre, radius) in &self.circles {
            points.push(centre - Vec2::splat(radius));
            points.push(centre + Vec2::splat(radius));
        }
        for (start, height, text) in &self.texts {
            let columns = text
                .lines()
                .map(|line| line.chars().count())
                .max()
                .unwrap_or(0) as f32;
            let lines = text.lines().count().max(1) as f32;
            points.push(*start - Vec2::new(0.0, *height));
            points.push(*start + Vec2::new(columns * height * 0.6, (lines - 1.0) * height * 1.2));
        }
        points.extend(self.fills.iter().flatten());
        points.extend(self.masks.iter().flatten());
        for (rect, _) in &self.images {
            points.extend([rect.min, rect.max]);
        }
        let first = *points.first()?;
        Some(
            points
                .iter()
                .fold(Rect::from_min_max(first, first), |rect, point| {
                    rect.union(Rect::from_min_max(*point, *point))
                }),
        )
    }
}

/// What a mark draws, the way `paint` draws it.
pub fn shapes(mark: &Mark) -> Shapes<'_> {
    let mut shapes = Shapes::default();
    let a = Pos2::from(mark.start);
    let b = Pos2::from(mark.end);
    let at = |x: f32, y: f32| a + Vec2::new(x, y);
    match mark.tool {
        Tool::Wall | Tool::Wire => shapes.segments.push([a, b]),
        Tool::Circle => shapes.circles.push((a, a.distance(b))),
        Tool::Text => {
            shapes.texts.push((a, (b.y - a.y).abs(), mark.text.clone()));
            shapes.text_angle = mark.angle;
        }
        Tool::Image => shapes.images.push((Rect::from_two_pos(a, b), &mark.bitmap)),
        Tool::ImportedSymbol | Tool::Path => {
            shapes.segments.extend(
                mark.segments
                    .iter()
                    .map(|[start, end]| [a + Vec2::from(*start), a + Vec2::from(*end)]),
            );
            shapes.texts.extend(mark.labels.iter().map(|label| {
                (
                    a + Vec2::from(label.start),
                    (label.start[1] - label.end[1]).abs(),
                    label.text.clone(),
                )
            }));
            shapes.fills.extend(
                mark.fills
                    .iter()
                    .map(|outline| outline.iter().map(|point| a + Vec2::from(*point)).collect()),
            );
        }
        Tool::Resistor | Tool::Capacitor => shapes.segments.extend(
            super::original_symbol_segments(mark.tool)
                .iter()
                .map(|[start, end]| [a + *start, a + *end]),
        ),
        Tool::Lamp => {
            shapes.circles.push((a, 9.0));
            for y in [-6.0, 6.0] {
                shapes.segments.push([at(-6.0, y), at(6.0, -y)]);
            }
        }
        Tool::Outlet => {
            shapes.circles.push((a, 9.0));
            for x in [-3.0, 3.0] {
                shapes.circles.push((at(x, 0.0), 1.5));
            }
        }
        Tool::Switch => {
            shapes.circles.push((a, 4.0));
            shapes.segments.push([at(3.0, -3.0), at(11.0, -11.0)]);
        }
        Tool::ThreePhaseOutlet => {
            shapes.circles.push((a, 9.0));
            for x in [-4.0, 0.0, 4.0] {
                shapes.segments.push([at(x, -3.0), at(x, 3.0)]);
            }
        }
        Tool::PhoneOutlet => {
            let corners = [at(-9.0, -9.0), at(9.0, -9.0), at(9.0, 9.0), at(-9.0, 9.0)];
            for index in 0..4 {
                shapes
                    .segments
                    .push([corners[index], corners[(index + 1) % 4]]);
            }
            shapes.texts.push((at(-3.0, 4.0), 10.0, "T".into()));
        }
        Tool::Junction if mark.style == "dosa" => shapes.circles.push((at(0.0, 0.0), 5.0)),
        Tool::Junction => shapes.fills.push(
            (0..16)
                .map(|index| {
                    let angle = std::f32::consts::TAU * index as f32 / 16.0;
                    at(4.0 * angle.cos(), 4.0 * angle.sin())
                })
                .collect(),
        ),
        Tool::Select
        | Tool::Measure
        | Tool::Rectangle
        | Tool::Erase
        | Tool::Arc
        | Tool::Dimension
        | Tool::Trim
        | Tool::Break
        | Tool::Stretch
        | Tool::Increment
        | Tool::EditText
        | Tool::Link
        | Tool::Area
        | Tool::MirrorLine
        | Tool::ErasePart
        | Tool::RevisionCloud
        | Tool::RevisionArrow
        | Tool::PlacePicture
        | Tool::Legend
        | Tool::Room
        | Tool::Stairs
        | Tool::Corner
        | Tool::Door
        | Tool::TextBall
        | Tool::MarkSymbol
        | Tool::WireMark
        | Tool::ScaleImage
        | Tool::MaskBox
        | Tool::TrunkToggle
        | Tool::Channel
        | Tool::AreaMark
        | Tool::FillText
        | Tool::JunctionSwap
        | Tool::Construct
        | Tool::RoundCorner
        | Tool::Offset
        | Tool::Split
        | Tool::InsertNode
        | Tool::DeleteNode
        | Tool::TrimLength
        | Tool::SetOrigin
        | Tool::PartNumber
        | Tool::PartNumberErase
        | Tool::Cabinet
        | Tool::BasePoint
        | Tool::Duct
        | Tool::PlaceBoxes
        | Tool::Terminal
        | Tool::TerminalText
        | Tool::SewTerminal
        | Tool::Shield
        | Tool::Busbar => {}
    }
    // FSTYLE solid: filled rectangles and circles.
    if matches!(mark.tool, Tool::Rectangle | Tool::Circle) {
        shapes.fills.extend(
            mark.fills
                .iter()
                .map(|outline| outline.iter().map(|point| a + Vec2::from(*point)).collect()),
        );
    }
    if mark.style == "mask" {
        shapes.masks = std::mem::take(&mut shapes.fills);
    } else {
        shapes.style = &mark.style;
    }
    shapes.color = mark.color;
    shapes.pen = mark.pen;
    // Labels added to built-in symbols (Märk symbol) belong to them as well.
    if !matches!(mark.tool, Tool::ImportedSymbol | Tool::Path) {
        shapes.texts.extend(mark.labels.iter().map(|label| {
            (a + Vec2::from(label.start), (label.start[1] - label.end[1]).abs(), label.text.clone())
        }));
    }
    shapes
}

/// EasyEL's point locks (PLås): the next picked point jumps to such a point.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SnapMode {
    /// EPT
    End,
    /// MID
    Mid,
    /// CEN
    Centre,
    /// INT
    Intersection,
    /// ON
    Nearest,
}

impl SnapMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::End => "ändpunkt",
            Self::Mid => "mittpunkt",
            Self::Centre => "centrum",
            Self::Intersection => "korspunkt",
            Self::Nearest => "närmaste punkt",
        }
    }
}

pub fn closest_on_segment(point: Pos2, [a, b]: [Pos2; 2]) -> Pos2 {
    let segment = b - a;
    let fraction =
        ((point - a).dot(segment) / segment.length_sq().max(f32::EPSILON)).clamp(0.0, 1.0);
    a + fraction * segment
}

fn intersection([a, b]: [Pos2; 2], [c, d]: [Pos2; 2]) -> Option<Pos2> {
    let (r, s) = (b - a, d - c);
    let denominator = r.x * s.y - r.y * s.x;
    if denominator.abs() < 1e-9 {
        return None;
    }
    let t = ((c - a).x * s.y - (c - a).y * s.x) / denominator;
    let u = ((c - a).x * r.y - (c - a).y * r.x) / denominator;
    let inside = -1e-4..=1.0 + 1e-4;
    (inside.contains(&t) && inside.contains(&u)).then(|| a + t * r)
}

/// The snap point of `mode` closest to `point`, within `radius`.
pub fn object_snap<'a>(
    marks: impl Iterator<Item = &'a Mark>,
    mode: SnapMode,
    point: Pos2,
    radius: f32,
) -> Option<Pos2> {
    let mut segments = Vec::new();
    let mut circles = Vec::new();
    for mark in marks {
        let shapes = shapes(mark);
        segments.extend(shapes.segments);
        circles.extend(shapes.circles);
        if mode == SnapMode::Centre
            && matches!(mark.tool, Tool::ImportedSymbol | Tool::Text | Tool::Image)
        {
            // A symbol's centre is its insertion point.
            circles.push((Pos2::from(mark.start), 0.0));
        }
    }
    let candidates: Vec<Pos2> = match mode {
        SnapMode::End => segments.iter().flatten().copied().collect(),
        SnapMode::Mid => segments.iter().map(|[a, b]| a.lerp(*b, 0.5)).collect(),
        SnapMode::Centre => circles.iter().map(|(centre, _)| *centre).collect(),
        SnapMode::Nearest => segments
            .iter()
            .map(|segment| closest_on_segment(point, *segment))
            .chain(
                circles
                    .iter()
                    .filter(|(_, radius)| *radius > 0.0)
                    .map(|&(centre, radius)| centre + (point - centre).normalized() * radius),
            )
            .collect(),
        SnapMode::Intersection => {
            let near: Vec<[Pos2; 2]> = segments
                .into_iter()
                .filter(|segment| closest_on_segment(point, *segment).distance(point) <= radius)
                .collect();
            let mut found = Vec::new();
            for (index, first) in near.iter().enumerate() {
                for second in &near[index + 1..] {
                    found.extend(intersection(*first, *second));
                }
            }
            found
        }
    };
    candidates
        .into_iter()
        .filter(|candidate| candidate.distance(point) <= radius)
        .min_by(|a, b| a.distance_sq(point).total_cmp(&b.distance_sq(point)))
}

/// Moves every point of a mark through `map`; `scale` resizes texts with it.
pub fn transform(mark: &mut Mark, map: &dyn Fn(Pos2) -> Pos2, scale: f32) {
    let old = Pos2::from(mark.start);
    let new = map(old);
    let relative = |point: [f32; 2]| -> [f32; 2] { (map(old + Vec2::from(point)) - new).into() };
    for segment in &mut mark.segments {
        *segment = segment.map(relative);
    }
    for outline in &mut mark.fills {
        for point in outline.iter_mut() {
            *point = relative(*point);
        }
    }
    for label in &mut mark.labels {
        let size = Vec2::from(label.end) - Vec2::from(label.start);
        label.start = relative(label.start);
        label.end = (Vec2::from(label.start) + size * scale.abs()).into();
    }
    let end = Pos2::from(mark.end);
    if mark.tool == Tool::Text {
        // A turned drawing turns its texts with it.
        let turn = map(old + Vec2::X) - new;
        if (turn.length() - scale.abs()).abs() < 1e-3 * scale.abs().max(1.0) && turn.length() > 0.0 {
            let degrees = -turn.y.atan2(turn.x).to_degrees();
            mark.angle = (mark.angle + degrees).rem_euclid(360.0);
            if mark.angle > 359.999 || mark.angle < 1e-3 {
                mark.angle = 0.0;
            }
        }
    }
    mark.start = new.into();
    mark.end = match mark.tool {
        Tool::Text => (new + (end - old) * scale.abs()).into(),
        Tool::Image => {
            let corners = Rect::from_two_pos(new, map(end));
            mark.start = corners.min.into();
            corners.max.into()
        }
        _ => map(end).into(),
    };
}

/// Båge (ARCB): the arc from `a` through `b` to `c` as short segments; a straight
/// line when the points are in line.
pub fn arc_through(a: Pos2, b: Pos2, c: Pos2) -> Vec<[Pos2; 2]> {
    let d = 2.0 * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
    if d.abs() < 1e-6 {
        return vec![[a, c]];
    }
    let sq = |p: Pos2| p.x * p.x + p.y * p.y;
    let centre = Pos2::new(
        (sq(a) * (b.y - c.y) + sq(b) * (c.y - a.y) + sq(c) * (a.y - b.y)) / d,
        (sq(a) * (c.x - b.x) + sq(b) * (a.x - c.x) + sq(c) * (b.x - a.x)) / d,
    );
    let radius = centre.distance(a);
    let angle = |p: Pos2| (p.y - centre.y).atan2(p.x - centre.x);
    let tau = std::f32::consts::TAU;
    let start = angle(a);
    let mut sweep = (angle(c) - start).rem_euclid(tau);
    if (angle(b) - start).rem_euclid(tau) > sweep {
        sweep -= tau; // b lies on the other way round
    }
    let sides = ((48.0 * sweep.abs() / tau).ceil() as usize).max(2);
    let point = |index: usize| {
        let (sin, cos) = (start + sweep * index as f32 / sides as f32).sin_cos();
        centre + Vec2::new(cos, sin) * radius
    };
    (0..sides)
        .map(|index| [point(index), point(index + 1)])
        .collect()
}

/// Måttsättning: horizontal (DIMH), vertical (DIMV) or along the measured points
/// (DIMP), an angle (DIMA), a radius (DIMR) or a diameter (DIMD).
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum DimKind {
    #[default]
    Horizontal,
    Vertical,
    Parallel,
    /// DIML: horizontal or vertical, whichever the placement shows.
    Linear,
    Angle,
    Radius,
    Diameter,
}

impl DimKind {
    /// Points to pick: two and the line's place, the vertex and both legs, or
    /// the circle and where the text goes.
    pub fn points(self) -> usize {
        match self {
            Self::Radius | Self::Diameter => 2,
            _ => 3,
        }
    }
}

/// The arrowhead of a dimension line (EasyCAD's Dimension Styles, Arrowhead Type).
#[derive(Clone, Copy, PartialEq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum Arrowhead {
    /// A slash across the line's end, EasyEL's standard.
    #[default]
    Tick,
    Arrow,
    Dot,
    None,
}

impl Arrowhead {
    pub const ALL: [(Self, &str); 4] = [(Self::Tick, "Snedstreck"), (Self::Arrow, "Pil"), (Self::Dot, "Punkt"), (Self::None, "Ingen")];
}

/// DSTYLES: how dimensions look, with EasyEL's Standard values (drawing in mm).
#[derive(Clone, PartialEq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct DimStyle {
    pub arrow: Arrowhead,
    pub arrow_length: f32,
    pub arrow_height: f32,
    /// Offset Dim Point: the gap between the measured point and the extension line.
    pub offset: f32,
    /// Extend past: how far the extension line runs past the dimension line.
    pub extend: f32,
    pub text_height: f32,
    pub decimals: u8,
    pub prefix: String,
    pub suffix: String,
    /// The text sits in a gap in the dimension line (VPos Centered); else above it.
    pub centered: bool,
}

impl Default for DimStyle {
    fn default() -> Self {
        Self {
            arrow: Arrowhead::Tick,
            arrow_length: 200.0,
            arrow_height: 88.9,
            offset: 50.0,
            extend: 200.0,
            text_height: 200.0,
            decimals: 0,
            prefix: String::new(),
            suffix: String::new(),
            centered: true,
        }
    }
}

impl DimStyle {
    /// The same style with only the text height set, for drawings in other units.
    pub fn sized(text_height: f32) -> Self {
        let k = text_height / 200.0;
        Self {
            arrow_length: 200.0 * k,
            arrow_height: 88.9 * k,
            offset: 50.0 * k,
            extend: 200.0 * k,
            text_height,
            ..Self::default()
        }
    }

    /// A measured value with the style's decimals, prefix and suffix.
    pub fn text(&self, value: f32) -> String {
        format!("{}{:.*}{}", self.prefix, usize::from(self.decimals), value, self.suffix)
    }

    /// The arrowhead at `tip` on a line coming from `along`'s opposite direction.
    fn head(&self, tip: Pos2, along: Vec2) -> Vec<[Pos2; 2]> {
        let normal = Vec2::new(-along.y, along.x);
        match self.arrow {
            Arrowhead::Tick => {
                let slash = (along + normal).normalized() * self.arrow_length / 2.0;
                vec![[tip - slash, tip + slash]]
            }
            Arrowhead::Arrow => {
                let back = tip - along * self.arrow_length;
                let side = normal * self.arrow_height / 2.0;
                vec![[tip, back + side], [tip, back - side], [back + side, back - side]]
            }
            Arrowhead::Dot => {
                let r = self.arrow_height / 2.0;
                let point = |i: usize| {
                    let (sin, cos) = (i as f32 * std::f32::consts::TAU / 8.0).sin_cos();
                    tip + Vec2::new(cos, sin) * r
                };
                (0..8).map(|i| [point(i), point(i + 1)]).collect()
            }
            Arrowhead::None => Vec::new(),
        }
    }
}

/// DIML: beside the points (left or right of them) it measures vertically, else horizontally.
pub fn linear_kind(a: Pos2, b: Pos2, place: Pos2) -> DimKind {
    let (low_x, high_x) = (a.x.min(b.x), a.x.max(b.x));
    let (low_y, high_y) = (a.y.min(b.y), a.y.max(b.y));
    let out_x = (low_x - place.x).max(place.x - high_x).max(0.0);
    let out_y = (low_y - place.y).max(place.y - high_y).max(0.0);
    if out_x > out_y { DimKind::Vertical } else { DimKind::Horizontal }
}

/// A number the way dimensions show it: whole when it is whole, else one decimal.
fn dim_number(value: f32) -> String {
    if (value - value.round()).abs() < 0.05 {
        format!("{}", value.round())
    } else {
        format!("{value:.1}")
    }
}

/// A path anchored at `anchor` with `segments` and one upright text centred at `at`.
fn dimension_mark(
    anchor: Pos2,
    segments: &[[Pos2; 2]],
    text: String,
    at: Pos2,
    text_height: f32,
) -> Mark {
    let width = text.chars().count() as f32 * text_height * 0.6;
    let baseline = Pos2::new(at.x - width / 2.0, at.y) - anchor;
    let mut mark = Mark::new(Tool::Path, anchor.into(), anchor.into());
    mark.segments = segments
        .iter()
        .map(|[p, q]| [(*p - anchor).into(), (*q - anchor).into()])
        .collect();
    mark.labels.push(super::SymbolLabel {
        start: baseline.into(),
        end: (baseline + Vec2::new(width, -text_height)).into(),
        text,
    });
    mark
}

/// DIMA: the angle at `vertex` between the legs towards `first` and `second`,
/// drawn as an arc through the first leg's distance.
pub fn angle_dimension(vertex: Pos2, first: Pos2, second: Pos2, text_height: f32) -> Option<Mark> {
    let radius = vertex.distance(first);
    if radius < 1e-3 || vertex.distance(second) < 1e-3 {
        return None;
    }
    let angle = |p: Pos2| (p.y - vertex.y).atan2(p.x - vertex.x);
    let start = angle(first);
    let mut sweep = (angle(second) - start).rem_euclid(std::f32::consts::TAU);
    if sweep > std::f32::consts::PI {
        sweep -= std::f32::consts::TAU; // the smaller angle, as EasyEL measures it
    }
    let sides = ((48.0 * sweep.abs() / std::f32::consts::TAU).ceil() as usize).max(2);
    let point = |t: f32| {
        let (sin, cos) = (start + sweep * t).sin_cos();
        vertex + Vec2::new(cos, sin) * radius
    };
    let mut segments: Vec<[Pos2; 2]> = (0..sides)
        .map(|i| {
            [
                point(i as f32 / sides as f32),
                point((i + 1) as f32 / sides as f32),
            ]
        })
        .collect();
    let far = point(1.0);
    segments.push([vertex, first]);
    segments.push([vertex, far]);
    let label = point(0.5)
        + (point(0.5) - vertex).normalized() * text_height * 1.2
        + Vec2::new(0.0, text_height / 2.0);
    Some(dimension_mark(
        vertex,
        &segments,
        format!("{}°", dim_number(sweep.abs().to_degrees())),
        label,
        text_height,
    ))
}

/// DIMR/DIMD: radius or diameter of the circle at `centre`, its line towards `toward`.
pub fn radial_dimension(
    centre: Pos2,
    radius: f32,
    toward: Pos2,
    diameter: bool,
    text_height: f32,
) -> Option<Mark> {
    let direction = (toward - centre).normalized();
    if radius < 1e-3 || !direction.x.is_finite() {
        return None;
    }
    let rim = centre + direction * radius;
    let from = if diameter {
        centre - direction * radius
    } else {
        centre
    };
    // Arrowhead on the rim.
    let side = Vec2::new(-direction.y, direction.x) * text_height * 0.3;
    let back = rim - direction * text_height * 0.8;
    let mut segments = vec![[from, rim], [rim, back + side], [rim, back - side]];
    if diameter {
        let back = from + direction * text_height * 0.8;
        segments.extend([[from, back + side], [from, back - side]]);
    }
    let text = if diameter {
        format!("Ø{}", dim_number(2.0 * radius))
    } else {
        format!("R{}", dim_number(radius))
    };
    let label = centre + direction * radius * 0.5 - Vec2::new(0.0, text_height * 0.3);
    Some(dimension_mark(centre, &segments, text, label, text_height))
}

/// The circle (centre, radius) of a drawn object nearest `point`, within `radius` of its rim.
pub fn nearest_circle(
    marks: &[Mark],
    editable: &dyn Fn(&Mark) -> bool,
    point: Pos2,
    radius: f32,
) -> Option<(Pos2, f32)> {
    marks
        .iter()
        .filter(|mark| editable(mark))
        .flat_map(|mark| shapes(mark).circles)
        .map(|(centre, r)| ((centre.distance(point) - r).abs(), (centre, r)))
        .filter(|(distance, _)| *distance <= radius)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, circle)| circle)
}

/// Mät area: area and perimeter of the closed outline through `points`.
pub fn area(points: &[Pos2]) -> (f32, f32) {
    let mut doubled = 0.0;
    let mut perimeter = 0.0;
    for (index, p) in points.iter().enumerate() {
        let q = points[(index + 1) % points.len()];
        doubled += p.x * q.y - q.x * p.y;
        perimeter += p.distance(q);
    }
    ((doubled / 2.0).abs(), perimeter)
}

/// Revideringsmoln (RMOLN): a scalloped cloud around the rectangle `a`–`b`,
/// arcs of about `bump` along each side, bulging outwards.
pub fn revision_cloud(a: Pos2, b: Pos2, bump: f32) -> Vec<[Pos2; 2]> {
    let rect = Rect::from_two_pos(a, b);
    let corners = [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()];
    let mut segments = Vec::new();
    for index in 0..4 {
        let (from, to) = (corners[index], corners[(index + 1) % 4]);
        let length = from.distance(to);
        let count = (length / bump).round().max(1.0) as usize;
        let along = (to - from) / count as f32;
        // Clockwise corners on screen: the outside is to the left of travel.
        let outward = Vec2::new(along.y, -along.x).normalized();
        for bump in 0..count {
            let start = from + along * bump as f32;
            let end = start + along;
            let middle = start + along * 0.5 + outward * along.length() * 0.5;
            segments.extend(arc_through(start, middle, end));
        }
    }
    segments
}

/// Revideringspil (RPIL): a triangle pointing at `tip` with room for the letter.
pub fn revision_arrow(tip: Pos2, size: f32) -> Vec<[Pos2; 2]> {
    let left = tip + Vec2::new(-size * 0.6, size);
    let right = tip + Vec2::new(size * 0.6, size);
    vec![[tip, right], [right, left], [left, tip]]
}

/// Trappa (TRAPPA): the outline from `a` to `b` with a step line every `tread`
/// across the longer side.
pub fn stairs(a: Pos2, b: Pos2, tread: f32) -> Vec<[Pos2; 2]> {
    let rect = Rect::from_two_pos(a, b);
    let mut segments = vec![
        [rect.left_top(), rect.right_top()],
        [rect.right_top(), rect.right_bottom()],
        [rect.right_bottom(), rect.left_bottom()],
        [rect.left_bottom(), rect.left_top()],
    ];
    let along_x = rect.width() >= rect.height();
    let length = if along_x { rect.width() } else { rect.height() };
    let steps = (length / tread).floor() as usize;
    for step in 1..=steps {
        let at = step as f32 * tread;
        if at >= length - 1e-3 {
            break;
        }
        segments.push(if along_x {
            [Pos2::new(rect.min.x + at, rect.min.y), Pos2::new(rect.min.x + at, rect.max.y)]
        } else {
            [Pos2::new(rect.min.x, rect.min.y + at), Pos2::new(rect.max.x, rect.min.y + at)]
        });
    }
    segments
}

/// Trappa svängd från ett hörn: the box with steps fanning out from corner `a`,
/// spaced `tread` along the far edges.
pub fn winder_stairs(a: Pos2, b: Pos2, tread: f32) -> Vec<[Pos2; 2]> {
    let rect = Rect::from_two_pos(a, b);
    let far = Pos2::new(if (b.x - a.x).abs() < 1e-3 { a.x } else { b.x }, b.y);
    let corner_x = Pos2::new(b.x, a.y);
    let corner_y = Pos2::new(a.x, b.y);
    let mut segments = vec![
        [rect.left_top(), rect.right_top()],
        [rect.right_top(), rect.right_bottom()],
        [rect.right_bottom(), rect.left_bottom()],
        [rect.left_bottom(), rect.left_top()],
    ];
    // The far edges walked from one side to the other.
    let total = corner_x.distance(far) + far.distance(corner_y);
    let steps = (total / tread.max(1.0)).floor() as usize;
    for step in 1..steps.max(1) {
        let mut at = step as f32 * tread;
        let point = if at <= corner_x.distance(far) {
            corner_x.lerp(far, at / corner_x.distance(far).max(1e-3))
        } else {
            at -= corner_x.distance(far);
            far.lerp(corner_y, at / far.distance(corner_y).max(1e-3))
        };
        segments.push([a, point]);
    }
    segments
}

/// Cirkulär trappa: an annulus sector round `centre` from `start` (radians) through
/// `sweep`, inner radius `inner`, outer `outer`, a step each `tread` along the middle.
pub fn round_stairs(centre: Pos2, inner: f32, outer: f32, start: f32, sweep: f32, tread: f32) -> Vec<[Pos2; 2]> {
    let at = |radius: f32, angle: f32| centre + Vec2::angled(angle) * radius;
    let mut segments = Vec::new();
    let pieces = ((sweep.abs() / std::f32::consts::TAU) * 96.0).ceil().max(4.0) as usize;
    for piece in 0..pieces {
        let (t0, t1) = (start + sweep * piece as f32 / pieces as f32, start + sweep * (piece + 1) as f32 / pieces as f32);
        segments.push([at(outer, t0), at(outer, t1)]);
        if inner > 0.0 {
            segments.push([at(inner, t0), at(inner, t1)]);
        }
    }
    let middle = (inner + outer) / 2.0;
    let steps = ((middle * sweep.abs()) / tread.max(1.0)).round().max(1.0) as usize;
    for step in 0..=steps {
        let angle = start + sweep * step as f32 / steps as f32;
        segments.push([at(inner, angle), at(outer, angle)]);
    }
    segments
}

/// Fixa hörn (HORN): the end of each line nearest their crossing moves onto it.
/// `None` when the lines are parallel.
pub fn corner(first: [Pos2; 2], second: [Pos2; 2]) -> Option<([Pos2; 2], [Pos2; 2])> {
    let (d1, d2) = (first[1] - first[0], second[1] - second[0]);
    let cross = d1.x * d2.y - d1.y * d2.x;
    if cross.abs() < 1e-6 {
        return None;
    }
    let t = ((second[0] - first[0]).x * d2.y - (second[0] - first[0]).y * d2.x) / cross;
    let meet = first[0] + d1 * t;
    let fix = |[a, b]: [Pos2; 2]| if a.distance(meet) < b.distance(meet) { [meet, b] } else { [a, meet] };
    Some((fix(first), fix(second)))
}

/// `point` mirrored in the line through `a` and `b`.
pub fn mirror_in_line(point: Pos2, a: Pos2, b: Pos2) -> Pos2 {
    let along = (b - a).normalized();
    if !along.x.is_finite() {
        return point;
    }
    let foot = a + along * (point - a).dot(along);
    foot + (foot - point)
}

/// Gruppera (GROUP): one path object holding everything the marks draw
/// (circles become polygons). Pictures cannot be grouped.
pub fn group(marks: &[&Mark]) -> Option<Mark> {
    let anchor = Pos2::from(marks.first()?.start);
    let mut grouped = Mark::new(Tool::Path, anchor.into(), anchor.into());
    let relative = |p: Pos2| -> [f32; 2] { (p - anchor).into() };
    for mark in marks {
        let shapes = shapes(mark);
        grouped.segments.extend(
            shapes
                .segments
                .iter()
                .map(|[p, q]| [relative(*p), relative(*q)]),
        );
        for (centre, radius) in shapes.circles {
            let point = |index: usize| {
                let (sin, cos) = (std::f32::consts::TAU * index as f32 / 48.0).sin_cos();
                centre + Vec2::new(cos, sin) * radius
            };
            grouped
                .segments
                .extend((0..48).map(|index| [relative(point(index)), relative(point(index + 1))]));
        }
        grouped
            .labels
            .extend(shapes.texts.into_iter().map(|(start, height, text)| {
                let width = text
                    .lines()
                    .map(|line| line.chars().count())
                    .max()
                    .unwrap_or(0) as f32
                    * height
                    * 0.6;
                super::SymbolLabel {
                    start: relative(start),
                    end: relative(start + Vec2::new(width, -height)),
                    text,
                }
            }));
        grouped.fills.extend(
            shapes
                .fills
                .into_iter()
                .map(|outline| outline.into_iter().map(relative).collect()),
        );
        if grouped.sheet.is_empty() {
            grouped.sheet.clone_from(&mark.sheet);
        }
    }
    (!grouped.segments.is_empty() || !grouped.labels.is_empty() || !grouped.fills.is_empty())
        .then_some(grouped)
}

/// Explodera (EXPL) and Ogruppera (UNGROUP): a symbol or path as single lines,
/// texts and areas; `None` for objects that are already single.
pub fn explode(mark: &Mark) -> Option<Vec<Mark>> {
    if matches!(
        mark.tool,
        Tool::Wall | Tool::Wire | Tool::Circle | Tool::Text | Tool::Image | Tool::Link
    ) || (mark.tool == Tool::Path
        && mark.segments.len() <= 1
        && mark.labels.is_empty()
        && mark.fills.is_empty())
    {
        return None;
    }
    let shapes = shapes(mark);
    let mut parts = Vec::new();
    for [p, q] in shapes.segments {
        let mut line = Mark::new(Tool::Path, p.into(), p.into());
        line.segments = vec![[[0.0, 0.0], (q - p).into()]];
        parts.push(line);
    }
    for (centre, radius) in shapes.circles {
        parts.push(Mark::new(
            Tool::Circle,
            centre.into(),
            (centre + Vec2::new(radius, 0.0)).into(),
        ));
    }
    for (start, height, text) in shapes.texts {
        let width = text
            .lines()
            .map(|line| line.chars().count())
            .max()
            .unwrap_or(0) as f32
            * height
            * 0.6;
        let mut label = Mark::new(
            Tool::Text,
            start.into(),
            (start + Vec2::new(width, -height)).into(),
        );
        label.text = text;
        parts.push(label);
    }
    for outline in shapes.fills {
        let Some(&first) = outline.first() else {
            continue;
        };
        let mut area = Mark::new(Tool::Path, first.into(), first.into());
        area.fills = vec![outline.iter().map(|p| (*p - first).into()).collect()];
        parts.push(area);
    }
    for part in &mut parts {
        part.sheet.clone_from(&mark.sheet);
    }
    (!parts.is_empty()).then_some(parts)
}

/// Radera del av symbol (ERASESYM): removes the line or text of a symbol or path
/// nearest `point`. Returns false when nothing was near.
pub fn erase_part(
    marks: &mut Vec<Mark>,
    editable: &dyn Fn(&Mark) -> bool,
    point: Pos2,
    radius: f32,
) -> bool {
    // (mark, segment or label index, is label, distance)
    let mut best: Option<(usize, usize, bool, f32)> = None;
    for (index, mark) in marks.iter().enumerate() {
        if !editable(mark) || !matches!(mark.tool, Tool::ImportedSymbol | Tool::Path) {
            continue;
        }
        let a = Pos2::from(mark.start);
        for (at, [p, q]) in mark.segments.iter().enumerate() {
            let distance =
                closest_on_segment(point, [a + Vec2::from(*p), a + Vec2::from(*q)]).distance(point);
            if distance <= radius && best.is_none_or(|known| distance < known.3) {
                best = Some((index, at, false, distance));
            }
        }
        for (at, label) in mark.labels.iter().enumerate() {
            let rect = Rect::from_two_pos(a + Vec2::from(label.start), a + Vec2::from(label.end));
            let distance = rect.distance_to_pos(point);
            if distance <= radius && best.is_none_or(|known| distance < known.3) {
                best = Some((index, at, true, distance));
            }
        }
    }
    let Some((index, at, is_label, _)) = best else {
        return false;
    };
    let mark = &mut marks[index];
    if is_label {
        mark.labels.remove(at);
    } else {
        mark.segments.remove(at);
    }
    if mark.segments.is_empty() && mark.labels.is_empty() && mark.fills.is_empty() {
        marks.remove(index);
    }
    true
}

/// A dimension between `a` and `b` with its line through `place`: extension lines,
/// the dimension line with slash ticks and the measured length as text, all in one
/// path object anchored at `a`.
pub fn dimension(kind: DimKind, a: Pos2, b: Pos2, place: Pos2, style: &DimStyle) -> Option<Mark> {
    let text_height = style.text_height;
    let kind = if kind == DimKind::Linear { linear_kind(a, b, place) } else { kind };
    let (from, to) = match kind {
        DimKind::Linear => unreachable!("resolved above"),
        DimKind::Horizontal => (Pos2::new(a.x, place.y), Pos2::new(b.x, place.y)),
        DimKind::Vertical => (Pos2::new(place.x, a.y), Pos2::new(place.x, b.y)),
        DimKind::Angle => return angle_dimension(a, b, place, text_height),
        DimKind::Radius | DimKind::Diameter => return None, // picked on a circle: radial_dimension
        DimKind::Parallel => {
            let along = (b - a).normalized();
            let normal = Vec2::new(-along.y, along.x);
            let offset = (place - a).dot(normal);
            (a + normal * offset, b + normal * offset)
        }
    };
    let length = from.distance(to);
    if length < 1e-3 {
        return None;
    }
    let along = (to - from) / length;
    // Extension lines: from just off the measured point to a little past the line.
    let extension = |point: Pos2, foot: Pos2| {
        let reach = foot - point;
        let distance = reach.length();
        if distance < 1e-4 {
            return None;
        }
        let direction = reach / distance;
        let start = point + direction * style.offset.min(distance);
        Some([start, foot + direction * style.extend])
    };
    let mut segments: Vec<[Pos2; 2]> = [extension(a, from), extension(b, to)].into_iter().flatten().collect();
    let text = style.text(length);
    let width = text.chars().count() as f32 * text_height * 0.6;
    let mid = from.lerp(to, 0.5);
    // Upright text centred on the line: in a gap in it, or just above it.
    let gap = if along.x.abs() >= along.y.abs() { width + text_height * 0.6 } else { text_height * 1.6 };
    if style.centered && gap < length * 0.8 {
        segments.push([from, mid - along * gap / 2.0]);
        segments.push([mid + along * gap / 2.0, to]);
    } else {
        segments.push([from, to]);
    }
    segments.extend(style.head(from, -along));
    segments.extend(style.head(to, along));
    segments.retain(|[p, q]| p.distance(*q) > 1e-4);
    let baseline = if style.centered {
        Pos2::new(mid.x - width / 2.0, mid.y + text_height / 2.0)
    } else {
        Pos2::new(mid.x - width / 2.0, mid.y - text_height * 0.3)
    };
    let mut mark = Mark::new(Tool::Path, a.into(), a.into());
    mark.segments = segments
        .iter()
        .map(|[p, q]| [(*p - a).into(), (*q - a).into()])
        .collect();
    let label_start = baseline - a;
    mark.labels.push(super::SymbolLabel {
        start: label_start.into(),
        end: (label_start + Vec2::new(width, -text_height)).into(),
        text,
    });
    Some(mark)
}

/// Trimma (TRIMX): removes the piece of the line or path segment under `point` up to
/// the nearest crossings with other objects. Returns false when nothing was trimmed.
pub fn trim(
    marks: &mut Vec<Mark>,
    editable: &dyn Fn(&Mark) -> bool,
    point: Pos2,
    radius: f32,
) -> bool {
    let Some(picked) = pick_segment(marks, editable, point, radius) else {
        return false;
    };
    let (index, at, [a, b]) = picked;
    // Crossings with everything else visible on the sheet, as fractions along a → b.
    let mut cuts: Vec<f32> = Vec::new();
    for (other, mark) in marks.iter().enumerate() {
        if !editable(mark) {
            continue;
        }
        let shapes = shapes(mark);
        for (number, segment) in shapes.segments.iter().enumerate() {
            if other == index && (at.is_none() || at == Some(number)) {
                continue;
            }
            if let Some(cross) = intersection([a, b], *segment) {
                cuts.push((cross - a).length() / (b - a).length());
            }
        }
        for &(centre, r) in &shapes.circles {
            // Line–circle crossings.
            let d = b - a;
            let f = a - centre;
            let (qa, qb, qc) = (d.dot(d), 2.0 * f.dot(d), f.dot(f) - r * r);
            let disc = qb * qb - 4.0 * qa * qc;
            if disc >= 0.0 && qa > 0.0 {
                for t in [
                    (-qb - disc.sqrt()) / (2.0 * qa),
                    (-qb + disc.sqrt()) / (2.0 * qa),
                ] {
                    if (0.0..=1.0).contains(&t) {
                        cuts.push(t);
                    }
                }
            }
        }
    }
    let t = fraction([a, b], point);
    let epsilon = 1e-4;
    let low = cuts
        .iter()
        .copied()
        .filter(|cut| *cut < t - epsilon && *cut > epsilon)
        .fold(0.0_f32, f32::max);
    let high = cuts
        .iter()
        .copied()
        .filter(|cut| *cut > t + epsilon && *cut < 1.0 - epsilon)
        .fold(1.0_f32, f32::min);
    if low == 0.0 && high == 1.0 {
        return false; // no crossing: EasyEL leaves the object alone
    }
    cut_out(marks, picked, low, high);
    true
}

/// Bryt (BREAKX): removes the piece of a line between two points picked on it.
pub fn break_between(
    marks: &mut Vec<Mark>,
    editable: &dyn Fn(&Mark) -> bool,
    first: Pos2,
    second: Pos2,
    radius: f32,
) -> bool {
    let Some(picked) = pick_segment(marks, editable, first, radius) else {
        return false;
    };
    let segment = picked.2;
    if closest_on_segment(second, segment).distance(second) > radius {
        return false;
    }
    let (from, to) = (fraction(segment, first), fraction(segment, second));
    cut_out(marks, picked, from.min(to), from.max(to));
    true
}

/// Tänj (ELSTRETCH): moves every end point inside `window` by `offset`; objects lying
/// wholly inside move whole. Returns how many objects changed.
pub fn stretch(
    marks: &mut [Mark],
    editable: &dyn Fn(&Mark) -> bool,
    window: Rect,
    offset: Vec2,
) -> usize {
    let mut changed = 0;
    for mark in marks.iter_mut().filter(|mark| editable(mark)) {
        let whole = shapes(mark)
            .bounds()
            .is_some_and(|bounds| window.contains_rect(bounds));
        let start = Pos2::from(mark.start);
        let end = Pos2::from(mark.end);
        if whole {
            transform(mark, &|p| p + offset, 1.0);
            changed += 1;
            continue;
        }
        match mark.tool {
            Tool::Wire | Tool::Wall | Tool::Measure => {
                let (move_start, move_end) = (window.contains(start), window.contains(end));
                if move_start {
                    mark.start = (start + offset).into();
                }
                if move_end {
                    mark.end = (end + offset).into();
                }
                changed += usize::from(move_start || move_end);
            }
            Tool::Path => {
                let mut moved = false;
                for point in mark.segments.iter_mut().flatten() {
                    if window.contains(start + Vec2::from(*point)) {
                        *point = (Vec2::from(*point) + offset).into();
                        moved = true;
                    }
                }
                changed += usize::from(moved);
            }
            _ => {}
        }
    }
    changed
}

/// The line or path segment nearest `point`: (mark, path segment index or None
/// for a line object, its end points).
pub type Picked = (usize, Option<usize>, [Pos2; 2]);

pub fn pick_segment(
    marks: &[Mark],
    editable: &dyn Fn(&Mark) -> bool,
    point: Pos2,
    radius: f32,
) -> Option<Picked> {
    let mut best: Option<(Picked, f32)> = None;
    for (index, mark) in marks.iter().enumerate() {
        if !editable(mark) {
            continue;
        }
        let a = Pos2::from(mark.start);
        let candidates: Vec<(Option<usize>, [Pos2; 2])> = match mark.tool {
            Tool::Wire | Tool::Wall => vec![(None, [a, Pos2::from(mark.end)])],
            Tool::Path => mark
                .segments
                .iter()
                .enumerate()
                .map(|(at, [p, q])| (Some(at), [a + Vec2::from(*p), a + Vec2::from(*q)]))
                .collect(),
            _ => continue,
        };
        for (at, segment) in candidates {
            let distance = closest_on_segment(point, segment).distance(point);
            if distance <= radius && best.is_none_or(|(_, known)| distance < known) {
                best = Some(((index, at, segment), distance));
            }
        }
    }
    best.map(|(picked, _)| picked)
}

fn fraction([a, b]: [Pos2; 2], point: Pos2) -> f32 {
    (closest_on_segment(point, [a, b]) - a).length() / (b - a).length().max(f32::EPSILON)
}

/// Puts `new` (drawing coordinates) in place of the picked line or path segment.
pub fn replace_segment(marks: &mut [Mark], (index, at, _): Picked, new: [Pos2; 2]) {
    let mark = &mut marks[index];
    match at {
        None => {
            mark.start = new[0].into();
            mark.end = new[1].into();
        }
        Some(at) => {
            let anchor = Pos2::from(mark.start);
            mark.segments[at] = [(new[0] - anchor).into(), (new[1] - anchor).into()];
        }
    }
}

/// Removes the part between fractions `low` and `high` of the picked segment.
fn cut_out(marks: &mut Vec<Mark>, (index, at, [a, b]): Picked, low: f32, high: f32) {
    let epsilon = 1e-4;
    let pieces: Vec<[Pos2; 2]> = [(0.0, low), (high, 1.0)]
        .into_iter()
        .filter(|(from, to)| to - from > epsilon)
        .map(|(from, to)| [a.lerp(b, from), a.lerp(b, to)])
        .collect();
    match at {
        None => {
            let template = marks[index].clone();
            let mut replacement = pieces.iter().map(|[p, q]| {
                let mut piece = template.clone();
                piece.start = (*p).into();
                piece.end = (*q).into();
                piece
            });
            match replacement.next() {
                Some(first) => marks[index] = first,
                None => {
                    marks.remove(index);
                }
            }
            marks.extend(replacement);
        }
        Some(at) => {
            let mark = &mut marks[index];
            let anchor = Pos2::from(mark.start);
            let relative: Vec<[[f32; 2]; 2]> = pieces
                .iter()
                .map(|[p, q]| [(*p - anchor).into(), (*q - anchor).into()])
                .collect();
            mark.segments.splice(at..=at, relative);
            if mark.segments.is_empty() {
                marks.remove(index);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(start: [f32; 2], end: [f32; 2]) -> Mark {
        Mark::new(Tool::Wire, start, end)
    }

    #[test]
    fn hatch_and_offset_follow_the_outline() {
        let square = [Pos2::new(0.0, 0.0), Pos2::new(1000.0, 0.0), Pos2::new(1000.0, 1000.0), Pos2::new(0.0, 1000.0)];
        assert!(clockwise(&square));
        let inner = offset_outline(&square, 100.0);
        assert!((inner[0] - Pos2::new(100.0, 100.0)).length() < 0.01, "{inner:?}");
        assert!((inner[2] - Pos2::new(900.0, 900.0)).length() < 0.01);
        let flat = hatch(&square, 250.0, 0.0);
        assert_eq!(flat.len(), 3);
        assert!(flat.iter().all(|[a, b]| (a.x - 0.0).abs() < 0.01 && (b.x - 1000.0).abs() < 0.01));
        let slanted = hatch(&square, 250.0, 45.0);
        assert!(slanted.len() > 4);
        assert!(slanted.iter().flatten().all(|p| p.x > -0.1 && p.x < 1000.1 && p.y > -0.1 && p.y < 1000.1));
    }

    #[test]
    fn snaps_to_end_mid_intersection_and_centre() {
        let marks = [
            line([0., 0.], [100., 0.]),
            line([50., -50.], [50., 50.]),
            Mark::new(Tool::Circle, [200., 0.], [210., 0.]),
        ];
        let snap = |mode, x, y| object_snap(marks.iter(), mode, Pos2::new(x, y), 15.0);
        assert_eq!(snap(SnapMode::End, 95., 4.), Some(Pos2::new(100., 0.)));
        assert_eq!(snap(SnapMode::Mid, 47., 6.), Some(Pos2::new(50., 0.)));
        assert_eq!(
            snap(SnapMode::Intersection, 45., 5.),
            Some(Pos2::new(50., 0.))
        );
        assert_eq!(snap(SnapMode::Centre, 205., 3.), Some(Pos2::new(200., 0.)));
        assert!(
            snap(SnapMode::Nearest, 30., 6.)
                .unwrap()
                .distance(Pos2::new(30., 0.))
                < 1e-4
        );
        assert_eq!(snap(SnapMode::End, 300., 300.), None);
    }

    #[test]
    fn arc_through_three_points_passes_the_middle_one() {
        let segments = arc_through(Pos2::new(-10., 0.), Pos2::new(0., -10.), Pos2::new(10., 0.));
        assert!((segments[0][0] - Pos2::new(-10., 0.)).length() < 1e-3);
        assert!((segments.last().unwrap()[1] - Pos2::new(10., 0.)).length() < 1e-3);
        // Goes over the top (negative y), not under.
        assert!(segments.iter().flatten().all(|p| p.y < 1e-3));
        assert!(segments.iter().flatten().any(|p| (p.y + 10.).abs() < 0.2));
    }

    #[test]
    fn horizontal_dimension_reads_the_x_distance() {
        let mark = dimension(
            DimKind::Horizontal,
            Pos2::new(0., 0.),
            Pos2::new(120., 30.),
            Pos2::new(50., -20.),
            &DimStyle { centered: false, ..DimStyle::sized(8.0) },
        )
        .unwrap();
        assert_eq!(mark.labels[0].text, "120");
        let shapes = shapes(&mark);
        assert!(
            shapes
                .segments
                .contains(&[Pos2::new(0., -20.), Pos2::new(120., -20.)])
        );
        // EasyEL's Standard: the text in a gap, ticks, extension lines off the points.
        let standard = dimension(DimKind::Horizontal, Pos2::new(0., 0.), Pos2::new(10000., 0.), Pos2::new(5000., -1000.), &DimStyle::default()).unwrap();
        let lines = super::shapes(&standard).segments;
        assert!(lines.contains(&[Pos2::new(0., -50.), Pos2::new(0., -1200.)]), "{lines:?}");
        assert!(!lines.iter().any(|[p, q]| p.y == -1000. && q.y == -1000. && p.x < 5000. && q.x > 5000.));
        assert_eq!(standard.labels[0].text, "10000");
        let style = DimStyle { decimals: 1, prefix: "L=".into(), suffix: " mm".into(), ..DimStyle::default() };
        assert_eq!(style.text(1234.56), "L=1234.6 mm");
    }

    #[test]
    fn trimming_cuts_a_line_back_to_the_crossings() {
        let mut marks = vec![
            line([0., 0.], [100., 0.]),
            line([30., -10.], [30., 10.]),
            line([60., -10.], [60., 10.]),
        ];
        // Click between the two crossings: the middle piece goes.
        assert!(trim(&mut marks, &|_| true, Pos2::new(45., 1.), 5.0));
        let pieces: Vec<_> = marks
            .iter()
            .filter(|mark| mark.start[1] == 0. && mark.end[1] == 0.)
            .map(|mark| (mark.start[0].round(), mark.end[0].round()))
            .collect();
        assert_eq!(pieces, [(0., 30.), (60., 100.)]);
        // A line with no crossings is left alone.
        let mut alone = vec![line([0., 0.], [10., 0.])];
        assert!(!trim(&mut alone, &|_| true, Pos2::new(5., 0.), 5.0));
    }

    #[test]
    fn breaking_and_stretching_lines() {
        let mut marks = vec![line([0., 0.], [100., 0.])];
        assert!(break_between(
            &mut marks,
            &|_| true,
            Pos2::new(20., 1.),
            Pos2::new(70., -1.),
            5.0
        ));
        let mut pieces: Vec<_> = marks
            .iter()
            .map(|mark| (mark.start[0].round(), mark.end[0].round()))
            .collect();
        pieces.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(pieces, [(0., 20.), (70., 100.)]);

        let mut marks = vec![line([0., 0.], [100., 0.]), line([90., -5.], [95., 5.])];
        let window = Rect::from_min_max(Pos2::new(80., -10.), Pos2::new(120., 10.));
        assert_eq!(
            stretch(&mut marks, &|_| true, window, Vec2::new(20., 0.)),
            2
        );
        assert_eq!((marks[0].start, marks[0].end), ([0., 0.], [120., 0.]));
        assert_eq!((marks[1].start, marks[1].end), ([110., -5.], [115., 5.]));
    }

    #[test]
    fn angle_radius_and_area() {
        let mark =
            angle_dimension(Pos2::ZERO, Pos2::new(100., 0.), Pos2::new(0., -50.), 8.0).unwrap();
        assert_eq!(mark.labels[0].text, "90°");
        let mark = radial_dimension(Pos2::ZERO, 25.0, Pos2::new(0., 100.), true, 8.0).unwrap();
        assert_eq!(mark.labels[0].text, "Ø50");
        let (square, perimeter) = area(&[
            Pos2::ZERO,
            Pos2::new(1000., 0.),
            Pos2::new(1000., 2000.),
            Pos2::new(0., 2000.),
        ]);
        assert_eq!((square, perimeter), (2_000_000.0, 6000.0));
        let mirrored = mirror_in_line(Pos2::new(10., 0.), Pos2::ZERO, Pos2::new(1., 1.));
        assert!((mirrored - Pos2::new(0., 10.)).length() < 1e-4);
    }

    #[test]
    fn grouping_and_exploding_round_trip() {
        let mut text = Mark::new(Tool::Text, [0., 20.], [30., 10.]);
        text.text = "K1".into();
        let parts = [line([0., 0.], [10., 0.]), line([10., 0.], [10., 10.]), text];
        let grouped = group(&parts.iter().collect::<Vec<_>>()).unwrap();
        assert_eq!((grouped.segments.len(), grouped.labels.len()), (2, 1));
        let exploded = explode(&grouped).unwrap();
        assert_eq!(
            exploded
                .iter()
                .filter(|mark| mark.tool == Tool::Path)
                .count(),
            2
        );
        assert!(
            exploded.iter().any(|mark| mark.tool == Tool::Text
                && mark.text == "K1"
                && mark.start == [0., 20.])
        );
        let mut marks = vec![grouped];
        assert!(erase_part(&mut marks, &|_| true, Pos2::new(5., 0.5), 3.0));
        assert_eq!(marks[0].segments.len(), 1);
    }

    #[test]
    fn stairs_and_corners() {
        let steps = stairs(Pos2::ZERO, Pos2::new(1000., 900.), 250.0);
        assert_eq!(steps.len(), 4 + 3);
        let (a, b) = corner([Pos2::new(0., 0.), Pos2::new(90., 0.)], [Pos2::new(100., 10.), Pos2::new(100., 200.)]).unwrap();
        let close = |p: Pos2, q: Pos2| p.distance(q) < 1e-3;
        assert!(close(a[0], Pos2::new(0., 0.)) && close(a[1], Pos2::new(100., 0.)), "{a:?}");
        assert!(close(b[0], Pos2::new(100., 0.)) && close(b[1], Pos2::new(100., 200.)), "{b:?}");
    }

    #[test]
    fn rotating_a_path_turns_its_segments_about_the_centre() {
        let mut mark = super::super::drawing_path(&[[0., 0.], [10., 0.]]).unwrap();
        let centre = Pos2::new(5., 0.);
        let (sin, cos) = std::f32::consts::FRAC_PI_2.sin_cos();
        let turn = |p: Pos2| {
            let v = p - centre;
            centre + Vec2::new(v.x * cos - v.y * sin, v.x * sin + v.y * cos)
        };
        transform(&mut mark, &turn, 1.0);
        let [a, b] = shapes(&mark).segments[0];
        assert!((a - Pos2::new(5., -5.)).length() < 1e-4, "{a:?}");
        assert!((b - Pos2::new(5., 5.)).length() < 1e-4, "{b:?}");
    }
}

/// TRIM / TRIMINT / TRIMTO: `segment` ending at `meet`, a point on its line. Inside the
/// segment the end on `keep`'s side stays; outside it, the nearer end moves out to `meet`.
pub fn cut_to([a, b]: [Pos2; 2], keep: Pos2, meet: Pos2) -> [Pos2; 2] {
    let t = (meet - a).dot(b - a) / (b - a).length_sq().max(f32::EPSILON);
    if t > 1e-4 && t < 1.0 - 1e-4 {
        if (a - meet).dot(keep - meet) > 0.0 { [a, meet] } else { [meet, b] }
    } else if a.distance(meet) < b.distance(meet) {
        [meet, b]
    } else {
        [a, meet]
    }
}

/// The foot of the perpendicular from `point` to the infinite line through `a` and `b`.
pub fn closest_on_line(point: Pos2, [a, b]: [Pos2; 2]) -> Pos2 {
    let d = b - a;
    a + d * ((point - a).dot(d) / d.length_sq().max(f32::EPSILON))
}

/// Whether the segment touches or crosses `rect`.
pub fn segment_meets_rect([a, b]: [Pos2; 2], rect: Rect) -> bool {
    if rect.contains(a) || rect.contains(b) {
        return true;
    }
    let corners = [rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom()];
    (0..4).any(|index| intersection([a, b], [corners[index], corners[(index + 1) % 4]]).is_some())
}

/// Whether a closed outline runs clockwise as seen on screen (y grows downwards).
pub fn clockwise(points: &[Pos2]) -> bool {
    let n = points.len();
    (0..n).map(|i| {
        let (p, q) = (points[i], points[(i + 1) % n]);
        p.x * q.y - q.x * p.y
    }).sum::<f32>() > 0.0
}

/// A closed outline moved `distance` to the right of its drawing direction (as seen on
/// screen); each corner is where the moved neighbouring sides meet.
pub fn offset_outline(points: &[Pos2], distance: f32) -> Vec<Pos2> {
    let n = points.len();
    let side = |i: usize| {
        let (a, b) = (points[i], points[(i + 1) % n]);
        let d = (b - a).normalized();
        let shift = Vec2::new(-d.y, d.x) * distance;
        [a + shift, b + shift]
    };
    (0..n)
        .map(|i| {
            let (before, after) = (side((i + n - 1) % n), side(i));
            line_crossing(before, after).unwrap_or(after[0])
        })
        .collect()
}

/// Hatch lines `spacing` apart at `angle` degrees across a closed outline.
pub fn hatch(points: &[Pos2], spacing: f32, angle: f32) -> Vec<[Pos2; 2]> {
    let n = points.len();
    if n < 3 || spacing <= 0.0 {
        return Vec::new();
    }
    let (sin, cos) = angle.to_radians().sin_cos();
    // Turn the outline so the hatch runs along x, scan, and turn the pieces back.
    let turn = |p: Pos2| Pos2::new(p.x * cos + p.y * sin, -p.x * sin + p.y * cos);
    let back = |p: Pos2| Pos2::new(p.x * cos - p.y * sin, p.x * sin + p.y * cos);
    let turned: Vec<Pos2> = points.iter().map(|&p| turn(p)).collect();
    let (low, high) = turned.iter().fold((f32::MAX, f32::MIN), |(l, h), p| (l.min(p.y), h.max(p.y)));
    let mut lines = Vec::new();
    let mut y = (low / spacing).floor() * spacing + spacing;
    while y < high {
        let mut crossings: Vec<f32> = (0..n)
            .filter_map(|i| {
                let (a, b) = (turned[i], turned[(i + 1) % n]);
                ((a.y <= y) != (b.y <= y)).then(|| a.x + (y - a.y) / (b.y - a.y) * (b.x - a.x))
            })
            .collect();
        crossings.sort_by(f32::total_cmp);
        for pair in crossings.chunks_exact(2) {
            lines.push([back(Pos2::new(pair[0], y)), back(Pos2::new(pair[1], y))]);
        }
        y += spacing;
    }
    lines
}

/// Where two infinite lines cross; `None` when parallel.
pub fn line_crossing([a, b]: [Pos2; 2], [c, d]: [Pos2; 2]) -> Option<Pos2> {
    let (r, s) = (b - a, d - c);
    let denominator = r.x * s.y - r.y * s.x;
    if denominator.abs() < 1e-6 {
        return None;
    }
    let t = ((c - a).x * s.y - (c - a).y * s.x) / denominator;
    Some(a + t * r)
}

/// The polyline moved `distance` to its left (negative: right), with mitred corners.
pub fn offset_polyline(points: &[Pos2], distance: f32) -> Vec<Pos2> {
    let lines: Vec<[Pos2; 2]> = points
        .windows(2)
        .filter(|pair| pair[0] != pair[1])
        .map(|pair| {
            let direction = (pair[1] - pair[0]).normalized();
            let normal = Vec2::new(direction.y, -direction.x) * distance;
            [pair[0] + normal, pair[1] + normal]
        })
        .collect();
    let (Some(first), Some(last)) = (lines.first(), lines.last()) else {
        return Vec::new();
    };
    let mut result = vec![first[0]];
    for pair in lines.windows(2) {
        result.push(line_crossing(pair[0], pair[1]).unwrap_or(pair[0][1]));
    }
    result.push(last[1]);
    result
}

/// Kanalisation (INSTKANAL): both sides of a channel `width` wide along the
/// centre line, closed at its ends.
pub fn channel(points: &[Pos2], width: f32) -> Vec<[Pos2; 2]> {
    let left = offset_polyline(points, width / 2.0);
    let right = offset_polyline(points, -width / 2.0);
    if left.len() < 2 {
        return Vec::new();
    }
    let mut segments: Vec<[Pos2; 2]> = left.windows(2).chain(right.windows(2)).map(|pair| [pair[0], pair[1]]).collect();
    segments.push([left[0], right[0]]);
    segments.push([left[left.len() - 1], right[right.len() - 1]]);
    segments
}

/// Kanalisation of a kind: Stege (0) gets rungs between its rails, Vårdrumspanel (3)
/// a middle line; Plåtränna and Fönsterbänk are the two edges.
pub fn channel_kind(points: &[Pos2], width: f32, kind: usize) -> Vec<[Pos2; 2]> {
    let mut segments = channel(points, width);
    if segments.is_empty() {
        return segments;
    }
    match kind {
        0 => {
            let step = (width * 0.6).max(10.0);
            let (left, right) = (offset_polyline(points, width / 2.0), offset_polyline(points, -width / 2.0));
            for index in 0..points.len().saturating_sub(1) {
                let length = points[index].distance(points[index + 1]);
                let rungs = (length / step).floor() as usize;
                for rung in 1..rungs {
                    let t = rung as f32 * step / length;
                    segments.push([left[index].lerp(left[index + 1], t), right[index].lerp(right[index + 1], t)]);
                }
            }
        }
        3 => segments.extend(points.windows(2).map(|pair| [pair[0], pair[1]])),
        _ => {}
    }
    segments
}

/// The point `distance` from the wall line, on the side of `point`, level with it.
pub fn off_wall(point: Pos2, [a, b]: [Pos2; 2], distance: f32) -> Pos2 {
    let along = b - a;
    if along.length_sq() < f32::EPSILON {
        return point;
    }
    let foot = a + along * ((point - a).dot(along) / along.length_sq());
    let side = point - foot;
    let normal = if side.length_sq() < f32::EPSILON {
        Vec2::new(along.y, -along.x).normalized()
    } else {
        side.normalized()
    };
    foot + normal * distance
}

#[test]
fn linear_dimension_follows_the_placement() {
    let (a, b) = (Pos2::new(0., 0.), Pos2::new(40., 30.));
    assert_eq!(linear_kind(a, b, Pos2::new(20., -10.)), DimKind::Horizontal);
    assert_eq!(linear_kind(a, b, Pos2::new(60., 15.)), DimKind::Vertical);
    let mark = dimension(DimKind::Linear, a, b, Pos2::new(60., 15.), &DimStyle::sized(3.0)).unwrap();
    assert_eq!(mark.labels[0].text, "30");
}

#[test]
fn cut_to_keeps_the_picked_side_or_extends() {
    let line = [Pos2::new(0., 0.), Pos2::new(10., 0.)];
    assert_eq!(cut_to(line, Pos2::new(8., 0.), Pos2::new(4., 0.)), [Pos2::new(4., 0.), Pos2::new(10., 0.)]);
    assert_eq!(cut_to(line, Pos2::new(1., 0.), Pos2::new(4., 0.)), [Pos2::new(0., 0.), Pos2::new(4., 0.)]);
    assert_eq!(cut_to(line, Pos2::new(1., 0.), Pos2::new(15., 0.)), [Pos2::new(0., 0.), Pos2::new(15., 0.)]);
}

#[test]
fn channels_have_two_sides_and_keep_off_walls() {
    let path = [Pos2::new(0., 0.), Pos2::new(100., 0.), Pos2::new(100., 100.)];
    let left = offset_polyline(&path, 10.0);
    assert_eq!(left, vec![Pos2::new(0., -10.), Pos2::new(110., -10.), Pos2::new(110., 100.)]);
    assert_eq!(channel(&path, 20.0).len(), 6);
    let wall = [Pos2::new(0., 0.), Pos2::new(0., 500.)];
    assert_eq!(off_wall(Pos2::new(37., 200.), wall, 50.0), Pos2::new(50., 200.));
    assert_eq!(off_wall(Pos2::new(-3., 200.), wall, 50.0), Pos2::new(-50., 200.));
}
