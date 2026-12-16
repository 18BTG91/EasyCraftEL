//! EasyCAD's drawing commands (Rita-menyn): lines, circles, arcs, ellipses,
//! curves and polygons built from picked points, as line segments.
use eframe::egui::{Pos2, Vec2};
use std::f32::consts::TAU;

/// What a picked point found under it: a circle (centre, radius) or a line.
pub struct Picks<'a> {
    pub circle: &'a dyn Fn(Pos2) -> Option<(Pos2, f32)>,
    pub segment: &'a dyn Fn(Pos2) -> Option<[Pos2; 2]>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Construct {
    /// LINE: one straight line.
    #[default]
    Line,
    /// DBLN: two parallel lines `value` apart along the picked points.
    DoubleLine,
    /// LNPRP: from a point, perpendicular to the picked line.
    Perpendicular,
    /// LNPRPL: perpendicular from a point on the line, `value` long.
    PerpendicularLength,
    /// TANGENT: the line touching two circles.
    Tangent,
    /// POLY: a closed outline.
    Polygon,
    /// RPOLY: centre and a corner; `value` sides.
    RegularPolygon,
    /// BEZ: a Bezier curve with the points as its control points.
    Bezier,
    /// SPLINE / SPOLY: cubic B-spline, open or closed.
    Spline { closed: bool },
    /// PSPLINE / PSPOLY: parabolic (quadratic) B-spline, open or closed.
    ParabolicSpline { closed: bool },
    /// CIR2: the two ends of a diameter.
    CircleTwoPoints,
    /// CIR3: three points on the circle.
    CircleThreePoints,
    /// CIRR / CIRD: the centre; the radius or diameter is `value`.
    CircleRadius,
    CircleDiameter,
    /// CIRTAN2: a circle of radius `value` touching two circles, near the third point.
    CircleTangentTwo,
    /// CIRTAN3: the circle touching three circles.
    CircleTangentThree,
    /// DONUT: centre, outer and inner rim.
    Donut,
    /// ARCS: centre, start and end (counter-clockwise).
    ArcCentre,
    /// ARCR: centre, a radius `value`, then the start and end angles.
    ArcRadius,
    /// ARC3: start, a point on the arc and end.
    ArcThreePoints,
    /// CARCD: arcs each continuing the last one's direction.
    ChainedArcs,
    /// ARCW: a pie slice.
    Wedge,
    /// ELIPP: centre, end of one axis and a point giving the other.
    Ellipse,
    /// ELIPC: a circle seen at `value` degrees to the screen: centre and an axis end.
    EllipseAngled,
    /// ELIPI: centre, inclination, then the two axis diameters (the larger is the major).
    EllipseInclined,
    /// ELIPA: as the ellipse, then where the arc starts and ends.
    EllipticalArc,
    /// POINT: a small cross.
    Point,
    /// LARMTAREA (täckningsområde): the tip, the middle of the outer edge and how wide.
    Sector,
}

impl Construct {
    /// Points to pick; `None` means as many as wanted, ended with a right click.
    pub fn points(self) -> Option<usize> {
        Some(match self {
            Self::DoubleLine
            | Self::Polygon
            | Self::Bezier
            | Self::Spline { .. }
            | Self::ParabolicSpline { .. }
            | Self::ChainedArcs => return None,
            Self::Point | Self::CircleRadius | Self::CircleDiameter => 1,
            Self::Line
            | Self::Perpendicular
            | Self::PerpendicularLength
            | Self::Tangent
            | Self::RegularPolygon
            | Self::CircleTwoPoints
            | Self::EllipseAngled => 2,
            Self::CircleThreePoints
            | Self::CircleTangentTwo
            | Self::CircleTangentThree
            | Self::Donut
            | Self::ArcCentre
            | Self::ArcRadius
            | Self::ArcThreePoints
            | Self::Wedge
            | Self::Ellipse
            | Self::Sector => 3,
            Self::EllipticalArc => 5,
            Self::EllipseInclined => 4,
        })
    }

    /// A number asked for before drawing: its label and starting value.
    pub fn value(self) -> Option<(&'static str, f32)> {
        Some(match self {
            Self::DoubleLine => ("Avstånd mellan linjerna:", 10.0),
            Self::PerpendicularLength => ("Längd:", 100.0),
            Self::RegularPolygon => ("Antal sidor:", 6.0),
            Self::CircleRadius | Self::CircleTangentTwo => ("Radie:", 50.0),
            Self::CircleDiameter => ("Diameter:", 100.0),
            Self::ArcRadius => ("Radie:", 50.0),
            Self::EllipseAngled => ("Vinkel mot skärmen (0–90°):", 60.0),
            _ => return None,
        })
    }

    /// What to pick next, given how many points are already picked.
    pub fn prompt(self, picked: usize) -> &'static str {
        let open = "Ange punkt · Högerklick avslutar";
        match (self, picked) {
            (Self::Line, 0) => "Linje: ange startpunkt",
            (Self::Line, _) => "Linje: ange slutpunkt",
            (Self::DoubleLine, _) => "Dubbellinje: ange punkt · Högerklick avslutar",
            (Self::Perpendicular, 0) => "Vinkelrätt: klicka på linjen",
            (Self::Perpendicular, _) => "Vinkelrätt: ange punkten linjen går från",
            (Self::PerpendicularLength, 0) => "Vinkelrätt: ange punkt på linjen",
            (Self::PerpendicularLength, _) => "Vinkelrätt: ange vilken sida",
            (Self::Tangent, 0) => "Tangent: klicka på första cirkeln",
            (Self::Tangent, _) => "Tangent: klicka på andra cirkeln",
            (Self::Polygon, _) => "Polygon: ange hörn · Högerklick avslutar",
            (Self::RegularPolygon, 0) => "Regelbunden polygon: ange centrum",
            (Self::RegularPolygon, _) => "Regelbunden polygon: ange ett hörn",
            (Self::Bezier | Self::Spline { .. } | Self::ParabolicSpline { .. }, _) => open,
            (Self::CircleTwoPoints, 0) => "Cirkel: ange första punkten på diametern",
            (Self::CircleTwoPoints, _) => "Cirkel: ange andra punkten på diametern",
            (Self::CircleThreePoints, _) => "Cirkel: ange punkt på cirkeln",
            (Self::CircleRadius | Self::CircleDiameter, _) => "Cirkel: ange centrum",
            (Self::CircleTangentTwo, 0) => "Tangentcirkel: klicka på första cirkeln",
            (Self::CircleTangentTwo, 1) => "Tangentcirkel: klicka på andra cirkeln",
            (Self::CircleTangentTwo, _) => "Tangentcirkel: ange ungefär var den ska ligga",
            (Self::CircleTangentThree, _) => "Tangentcirkel: klicka på en cirkel",
            (Self::Donut, 0) => "Dubbelcirkel: ange centrum",
            (Self::Donut, 1) => "Dubbelcirkel: ange yttre cirkeln",
            (Self::Donut, _) => "Dubbelcirkel: ange inre cirkeln",
            (Self::ArcCentre | Self::Wedge, 0) => "Båge: ange centrum",
            (Self::ArcCentre | Self::Wedge, 1) => "Båge: ange startpunkt",
            (Self::ArcCentre | Self::Wedge, _) => "Båge: ange slutpunkt",
            (Self::ArcRadius, 0) => "Båge: ange centrum",
            (Self::ArcRadius, 1) => "Båge: ange startvinkel",
            (Self::ArcRadius, _) => "Båge: ange slutvinkel",
            (Self::EllipseAngled, 0) => "Ellips: ange centrum",
            (Self::EllipseAngled, _) => "Ellips: ange axelns ändpunkt",
            (Self::EllipseInclined, 0) => "Ellips: ange centrum",
            (Self::EllipseInclined, 1) => "Ellips: ange lutning",
            (Self::EllipseInclined, 2) => "Ellips: ange första axelns diameter",
            (Self::EllipseInclined, _) => "Ellips: ange andra axelns diameter",
            (Self::ArcThreePoints, 0) => "Båge: ange startpunkt",
            (Self::ArcThreePoints, 1) => "Båge: ange mittpunkt",
            (Self::ArcThreePoints, _) => "Båge: ange slutpunkt",
            (Self::ChainedArcs, 0) => "Kedjebågar: ange startpunkt",
            (Self::ChainedArcs, 1) => "Kedjebågar: ange startriktning",
            (Self::ChainedArcs, _) => "Kedjebågar: ange nästa punkt · Högerklick avslutar",
            (Self::Ellipse | Self::EllipticalArc, 0) => "Ellips: ange centrum",
            (Self::Ellipse | Self::EllipticalArc, 1) => "Ellips: ange änden på första axeln",
            (Self::EllipticalArc, 3) => "Elliptisk båge: ange var bågen börjar",
            (Self::EllipticalArc, 4..) => "Elliptisk båge: ange var bågen slutar",
            (Self::Ellipse | Self::EllipticalArc, _) => "Ellips: ange andra axelns längd",
            (Self::Point, _) => "Punkt: ange läge",
            (Self::Sector, 0) => "Täckningsområde: ange spetsen",
            (Self::Sector, 1) => "Täckningsområde: ange mitten av ytterkanten",
            (Self::Sector, _) => "Täckningsområde: ange hur brett området är",
        }
    }

    /// The fewest points that make something.
    fn least(self) -> usize {
        match self {
            Self::Polygon | Self::Bezier | Self::Spline { .. } | Self::ParabolicSpline { .. } => 3,
            _ => 2,
        }
    }
}

/// The segments `kind` makes from the picked `points`, or `None` while they make nothing.
pub fn build(kind: Construct, points: &[Pos2], value: f32, picks: &Picks) -> Option<Vec<[Pos2; 2]>> {
    if points.len() < kind.points().unwrap_or_else(|| kind.least()) {
        return None;
    }
    let segments = match kind {
        Construct::Line => vec![[points[0], points[1]]],
        Construct::DoubleLine => {
            let left = super::offset_polyline(points, value / 2.0);
            let right = super::offset_polyline(points, -value / 2.0);
            chain(&left).into_iter().chain(chain(&right)).collect()
        }
        Construct::Perpendicular => {
            let line = (picks.segment)(points[0])?;
            vec![[points[1], foot(points[1], line)]]
        }
        Construct::PerpendicularLength => {
            let line = (picks.segment)(points[0])?;
            let start = foot(points[0], line);
            let along = (line[1] - line[0]).normalized();
            let mut normal = Vec2::new(-along.y, along.x);
            if normal.dot(points[1] - start) < 0.0 {
                normal = -normal;
            }
            vec![[start, start + normal * value]]
        }
        Construct::Tangent => {
            let first = (picks.circle)(points[0])?;
            let second = (picks.circle)(points[1])?;
            vec![tangent_line(first, second, points[0], points[1])?]
        }
        Construct::Polygon => closed(points),
        Construct::RegularPolygon => {
            let sides = (value.round() as usize).clamp(3, 64);
            let radius = points[0].distance(points[1]);
            let start = angle(points[0], points[1]);
            let corners: Vec<Pos2> = (0..sides)
                .map(|index| around(points[0], radius, start + TAU * index as f32 / sides as f32))
                .collect();
            closed(&corners)
        }
        Construct::Bezier => chain(&bezier(points)),
        Construct::Spline { closed } => chain(&b_spline(points, 3, closed)),
        Construct::ParabolicSpline { closed } => chain(&b_spline(points, 2, closed)),
        Construct::CircleTwoPoints => {
            circle(points[0].lerp(points[1], 0.5), points[0].distance(points[1]) / 2.0)
        }
        Construct::CircleThreePoints => {
            let (centre, radius) = circumcircle(points[0], points[1], points[2])?;
            circle(centre, radius)
        }
        Construct::CircleRadius => circle(points[0], value),
        Construct::CircleDiameter => circle(points[0], value / 2.0),
        Construct::CircleTangentTwo => {
            let (c1, r1) = (picks.circle)(points[0])?;
            let (c2, r2) = (picks.circle)(points[1])?;
            let crossings = circle_crossings((c1, r1 + value), (c2, r2 + value));
            let centre = crossings
                .into_iter()
                .min_by(|a, b| a.distance(points[2]).total_cmp(&b.distance(points[2])))?;
            circle(centre, value)
        }
        Construct::CircleTangentThree => {
            let circles = [
                (picks.circle)(points[0])?,
                (picks.circle)(points[1])?,
                (picks.circle)(points[2])?,
            ];
            let (centre, radius) = apollonius(circles)?;
            circle(centre, radius)
        }
        Construct::Donut => {
            let outer = points[0].distance(points[1]);
            let inner = points[0].distance(points[2]);
            let mut both = circle(points[0], outer);
            both.extend(circle(points[0], inner));
            both
        }
        Construct::ArcCentre | Construct::Wedge => {
            let radius = points[0].distance(points[1]);
            let start = angle(points[0], points[1]);
            let mut sweep = (start - angle(points[0], points[2])).rem_euclid(TAU);
            if sweep < 1e-4 {
                sweep = TAU;
            }
            // y grows downwards: counter-clockwise on screen is a falling angle.
            let mut segments = arc(points[0], radius, start, -sweep);
            if kind == Construct::Wedge {
                let end = segments.last().map_or(points[1], |s| s[1]);
                segments.insert(0, [points[0], points[1]]);
                segments.push([end, points[0]]);
            }
            segments
        }
        Construct::ArcRadius => {
            let start = angle(points[0], points[1]);
            let mut sweep = (start - angle(points[0], points[2])).rem_euclid(TAU);
            if sweep < 1e-4 {
                sweep = TAU;
            }
            arc(points[0], value.abs().max(1e-3), start, -sweep)
        }
        Construct::EllipseAngled | Construct::EllipseInclined => {
            let centre = points[0];
            let (along, a, b) = if kind == Construct::EllipseAngled {
                let major = points[1] - centre;
                let a = major.length();
                let tilt = value.clamp(0.0, 90.0).to_radians();
                (major / a.max(1e-3), a, (a * tilt.cos()).max(1e-3))
            } else {
                let first = centre.distance(points[2]);
                let second = centre.distance(points[3]);
                let along = (points[1] - centre).normalized();
                (along, first.max(second), first.min(second).max(1e-3))
            };
            if a < 1e-3 || !along.x.is_finite() {
                return None;
            }
            let across = Vec2::new(-along.y, along.x);
            let curve: Vec<Pos2> = (0..=72)
                .map(|index| {
                    let t = TAU * index as f32 / 72.0;
                    centre + along * a * t.cos() + across * b * t.sin()
                })
                .collect();
            chain(&curve)
        }
        Construct::ArcThreePoints => super::arc_through(points[0], points[1], points[2]),
        Construct::ChainedArcs => {
            let mut segments = vec![[points[0], points[1]]];
            let mut direction = (points[1] - points[0]).normalized();
            let mut from = points[1];
            for &to in &points[2..] {
                let (piece, leaving) = tangent_arc(from, direction, to);
                segments.extend(piece);
                direction = leaving;
                from = to;
            }
            segments
        }
        Construct::Ellipse | Construct::EllipticalArc => {
            let centre = points[0];
            let major = points[1] - centre;
            let a = major.length();
            if a < 1e-3 {
                return None;
            }
            let along = major / a;
            let across = Vec2::new(-along.y, along.x);
            let b = (points[2] - centre).dot(across).abs().max(1e-3);
            let at = |t: f32| centre + along * a * t.cos() + across * b * t.sin();
            let parameter = |p: Pos2| {
                let d = p - centre;
                (d.dot(across) / b).atan2(d.dot(along) / a)
            };
            let (start, sweep) = if kind == Construct::EllipticalArc {
                let start = parameter(points[3]);
                let sweep = (parameter(points[4]) - start).rem_euclid(TAU);
                (start, if sweep < 1e-4 { TAU } else { sweep })
            } else {
                (0.0, TAU)
            };
            let sides = ((72.0 * sweep / TAU).ceil() as usize).max(4);
            let curve: Vec<Pos2> = (0..=sides)
                .map(|index| at(start + sweep * index as f32 / sides as f32))
                .collect();
            chain(&curve)
        }
        Construct::Sector => {
            let radius = points[0].distance(points[1]);
            let middle = angle(points[0], points[1]);
            let half = (angle(points[0], points[2]) - middle + std::f32::consts::PI).rem_euclid(TAU)
                - std::f32::consts::PI;
            // EasyEL's täckningsområde: a hatched triangle whose straight outer edge
            // is centred on the second point.
            let half = half.abs().clamp(0.01, 1.5);
            let across = Vec2::new(-middle.sin(), middle.cos()) * radius * half.tan();
            let corners = [points[0], points[1] - across, points[1] + across];
            let mut segments = vec![[corners[0], corners[1]], [corners[1], corners[2]], [corners[2], corners[0]]];
            let edge = corners[2] - corners[1];
            segments.extend(super::hatch(&corners, radius / 20.0, edge.y.atan2(edge.x).to_degrees()));
            segments
        }
        Construct::Point => {
            let p = points[0];
            let size = 3.0;
            vec![
                [p - Vec2::new(size, 0.0), p + Vec2::new(size, 0.0)],
                [p - Vec2::new(0.0, size), p + Vec2::new(0.0, size)],
            ]
        }
    };
    (!segments.is_empty()).then_some(segments)
}

fn chain(points: &[Pos2]) -> Vec<[Pos2; 2]> {
    points
        .windows(2)
        .filter(|pair| pair[0] != pair[1])
        .map(|pair| [pair[0], pair[1]])
        .collect()
}

fn closed(points: &[Pos2]) -> Vec<[Pos2; 2]> {
    let mut ring = points.to_vec();
    ring.push(points[0]);
    chain(&ring)
}

fn angle(centre: Pos2, point: Pos2) -> f32 {
    (point.y - centre.y).atan2(point.x - centre.x)
}

fn around(centre: Pos2, radius: f32, angle: f32) -> Pos2 {
    centre + Vec2::new(angle.cos(), angle.sin()) * radius
}

fn arc(centre: Pos2, radius: f32, start: f32, sweep: f32) -> Vec<[Pos2; 2]> {
    let sides = ((64.0 * sweep.abs() / TAU).ceil() as usize).max(2);
    let points: Vec<Pos2> = (0..=sides)
        .map(|index| around(centre, radius, start + sweep * index as f32 / sides as f32))
        .collect();
    chain(&points)
}

pub fn circle(centre: Pos2, radius: f32) -> Vec<[Pos2; 2]> {
    if radius <= 0.0 {
        return Vec::new();
    }
    arc(centre, radius, 0.0, TAU)
}

/// The foot of the perpendicular from `point` onto the (endless) line.
pub fn foot(point: Pos2, [a, b]: [Pos2; 2]) -> Pos2 {
    let along = b - a;
    a + along * ((point - a).dot(along) / along.length_sq().max(f32::EPSILON))
}

pub fn circumcircle(a: Pos2, b: Pos2, c: Pos2) -> Option<(Pos2, f32)> {
    let d = 2.0 * (a.x * (b.y - c.y) + b.x * (c.y - a.y) + c.x * (a.y - b.y));
    if d.abs() < 1e-6 {
        return None;
    }
    let sq = |p: Pos2| p.x * p.x + p.y * p.y;
    let centre = Pos2::new(
        (sq(a) * (b.y - c.y) + sq(b) * (c.y - a.y) + sq(c) * (a.y - b.y)) / d,
        (sq(a) * (c.x - b.x) + sq(b) * (a.x - c.x) + sq(c) * (b.x - a.x)) / d,
    );
    Some((centre, centre.distance(a)))
}

fn circle_crossings((c1, r1): (Pos2, f32), (c2, r2): (Pos2, f32)) -> Vec<Pos2> {
    let d = c1.distance(c2);
    if d < 1e-6 || d > r1 + r2 || d < (r1 - r2).abs() {
        return Vec::new();
    }
    let along = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
    let height = (r1 * r1 - along * along).max(0.0).sqrt();
    let direction = (c2 - c1) / d;
    let base = c1 + direction * along;
    let normal = Vec2::new(-direction.y, direction.x) * height;
    vec![base + normal, base - normal]
}

/// The outer tangent of two circles on the side of the picked points.
fn tangent_line(
    (c1, r1): (Pos2, f32),
    (c2, r2): (Pos2, f32),
    near1: Pos2,
    near2: Pos2,
) -> Option<[Pos2; 2]> {
    let d = c1.distance(c2);
    if d < 1e-6 || d <= (r1 - r2).abs() {
        return None;
    }
    let direction = (c2 - c1) / d;
    let normal = Vec2::new(-direction.y, direction.x);
    let cos = (r1 - r2) / d;
    let sin = (1.0 - cos * cos).max(0.0).sqrt();
    [1.0_f32, -1.0]
        .into_iter()
        .map(|side| {
            let n = direction * cos + normal * sin * side;
            [c1 + n * r1, c2 + n * r2]
        })
        .min_by(|a, b| {
            let cost = |t: &[Pos2; 2]| t[0].distance(near1) + t[1].distance(near2);
            cost(a).total_cmp(&cost(b))
        })
}

/// The smallest circle outside and touching three circles.
fn apollonius(circles: [(Pos2, f32); 3]) -> Option<(Pos2, f32)> {
    // |p - ci| = ri + r. Subtracting the first equation from the others gives two
    // equations linear in x, y and r: x, y as functions of r.
    let [(c1, r1), (c2, r2), (c3, r3)] = circles;
    let row = |(ci, ri): (Pos2, f32)| {
        // 2(ci - c1)·p + 2(ri - r1) r = |ci|² - |c1|² - ri² + r1²
        let a = 2.0 * (ci.x - c1.x);
        let b = 2.0 * (ci.y - c1.y);
        let c = 2.0 * (ri - r1);
        let k = ci.to_vec2().length_sq() - c1.to_vec2().length_sq() - ri * ri + r1 * r1;
        (a, b, c, k)
    };
    let (a1, b1, e1, k1) = row((c2, r2));
    let (a2, b2, e2, k2) = row((c3, r3));
    let det = a1 * b2 - a2 * b1;
    if det.abs() < 1e-6 {
        return None;
    }
    // a x + b y = k - e r
    let x0 = (k1 * b2 - k2 * b1) / det;
    let xr = (-e1 * b2 + e2 * b1) / det;
    let y0 = (a1 * k2 - a2 * k1) / det;
    let yr = (-a1 * e2 + a2 * e1) / det;
    // (x0 + xr r - c1x)² + (y0 + yr r - c1y)² = (r1 + r)²
    let (dx, dy) = (x0 - c1.x, y0 - c1.y);
    let qa = xr * xr + yr * yr - 1.0;
    let qb = 2.0 * (dx * xr + dy * yr - r1);
    let qc = dx * dx + dy * dy - r1 * r1;
    let roots: Vec<f32> = if qa.abs() < 1e-9 {
        vec![-qc / qb]
    } else {
        let disc = qb * qb - 4.0 * qa * qc;
        if disc < 0.0 {
            return None;
        }
        vec![(-qb + disc.sqrt()) / (2.0 * qa), (-qb - disc.sqrt()) / (2.0 * qa)]
    };
    let r = roots
        .into_iter()
        .filter(|r| *r > 1e-4)
        .min_by(f32::total_cmp)?;
    Some((Pos2::new(x0 + xr * r, y0 + yr * r), r))
}

/// The arc leaving `from` in `direction` and ending at `to`, and its direction there.
fn tangent_arc(from: Pos2, direction: Vec2, to: Pos2) -> (Vec<[Pos2; 2]>, Vec2) {
    let chord = to - from;
    let normal = Vec2::new(-direction.y, direction.x);
    let bend = normal.dot(chord);
    if bend.abs() < 1e-4 {
        return (vec![[from, to]], chord.normalized());
    }
    let t = chord.length_sq() / (2.0 * bend);
    let centre = from + normal * t;
    let radius = t.abs();
    let start = angle(centre, from);
    let end = angle(centre, to);
    // Bending towards the normal (t > 0) is a rising angle.
    let sweep = if t > 0.0 {
        (end - start).rem_euclid(TAU)
    } else {
        -(start - end).rem_euclid(TAU)
    };
    let segments = arc(centre, radius, start, sweep);
    let radial = (to - centre) / radius;
    let tangent = Vec2::new(-radial.y, radial.x) * sweep.signum();
    (segments, tangent)
}

fn bezier(control: &[Pos2]) -> Vec<Pos2> {
    let steps = 16 * control.len();
    (0..=steps)
        .map(|index| {
            let t = index as f32 / steps as f32;
            let mut points = control.to_vec();
            while points.len() > 1 {
                points = points.windows(2).map(|pair| pair[0].lerp(pair[1], t)).collect();
            }
            points[0]
        })
        .collect()
}

/// A uniform B-spline of `degree` (2 or 3); an open one starts and ends at the
/// first and last control points.
fn b_spline(control: &[Pos2], degree: usize, closed: bool) -> Vec<Pos2> {
    let mut points: Vec<Pos2> = control.to_vec();
    if closed {
        points.extend_from_slice(&control[..degree]);
    } else {
        for _ in 0..degree - 1 {
            points.insert(0, control[0]);
            points.push(control[control.len() - 1]);
        }
    }
    let steps = 12;
    let mut curve = Vec::new();
    for window in points.windows(degree + 1) {
        for index in 0..steps {
            curve.push(spline_piece(window, index as f32 / steps as f32));
        }
    }
    if let Some(window) = points.windows(degree + 1).last() {
        curve.push(spline_piece(window, 1.0));
    }
    curve
}

fn spline_piece(p: &[Pos2], t: f32) -> Pos2 {
    let weights: Vec<f32> = if p.len() == 4 {
        let s = 1.0 - t;
        vec![
            s * s * s / 6.0,
            (3.0 * t * t * t - 6.0 * t * t + 4.0) / 6.0,
            (-3.0 * t * t * t + 3.0 * t * t + 3.0 * t + 1.0) / 6.0,
            t * t * t / 6.0,
        ]
    } else {
        vec![(1.0 - t) * (1.0 - t) / 2.0, (-2.0 * t * t + 2.0 * t + 1.0) / 2.0, t * t / 2.0]
    };
    let mut sum = Vec2::ZERO;
    for (point, weight) in p.iter().zip(weights) {
        sum += point.to_vec2() * weight;
    }
    sum.to_pos2()
}

/// Avrunda (FIL/TFIL) or klipp (CHAM/TCHAM) the corner between two lines:
/// the lines shortened to where the rounding starts, and the rounding itself.
/// Each line keeps the end further from the corner.
pub fn round_corner(
    first: [Pos2; 2],
    second: [Pos2; 2],
    size: f32,
    chamfer: bool,
) -> Option<([Pos2; 2], [Pos2; 2], Vec<[Pos2; 2]>)> {
    let corner = super::line_crossing(first, second)?;
    let far = |[a, b]: [Pos2; 2]| if a.distance(corner) > b.distance(corner) { a } else { b };
    let (far1, far2) = (far(first), far(second));
    let u1 = (far1 - corner).normalized();
    let u2 = (far2 - corner).normalized();
    let between = u1.dot(u2).clamp(-1.0, 1.0).acos();
    if !(1e-3..std::f32::consts::PI - 1e-3).contains(&between) {
        return None;
    }
    let (t1, t2, rounding) = if chamfer {
        let t1 = corner + u1 * size;
        let t2 = corner + u2 * size;
        (t1, t2, vec![[t1, t2]])
    } else {
        let distance = size / (between / 2.0).tan();
        let t1 = corner + u1 * distance;
        let t2 = corner + u2 * distance;
        let bisector = (u1 + u2).normalized();
        let centre = corner + bisector * (size / (between / 2.0).sin());
        let middle = centre + (corner - centre).normalized() * size;
        (t1, t2, super::arc_through(t1, middle, t2))
    };
    Some(([far1, t1], [far2, t2], rounding))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picks_nothing() -> Picks<'static> {
        Picks { circle: &|_| None, segment: &|_| None }
    }

    fn p(x: f32, y: f32) -> Pos2 {
        Pos2::new(x, y)
    }

    fn on_circle(segments: &[[Pos2; 2]], centre: Pos2, radius: f32) -> bool {
        segments
            .iter()
            .flatten()
            .all(|q| (q.distance(centre) - radius).abs() < 0.01)
    }

    #[test]
    fn arcr_elipc_and_elipi_follow_easycad() {
        let picks = picks_nothing();
        // ARCR: the radius is typed, the picks only give the angles.
        let arc = build(Construct::ArcRadius, &[p(0., 0.), p(3., 0.), p(0., -40.)], 10.0, &picks).unwrap();
        assert!(on_circle(&arc, p(0., 0.), 10.0));
        let extent = |segments: &[[Pos2; 2]]| {
            segments.iter().flatten().fold((f32::MAX, f32::MIN, f32::MAX, f32::MIN), |e, q| {
                (e.0.min(q.x), e.1.max(q.x), e.2.min(q.y), e.3.max(q.y))
            })
        };
        // ELIPC at 60 degrees: the minor axis is half the major.
        let angled = build(Construct::EllipseAngled, &[p(0., 0.), p(20., 0.)], 60.0, &picks).unwrap();
        let (x0, x1, y0, y1) = extent(&angled);
        assert!((x1 - x0 - 40.0).abs() < 0.1 && (y1 - y0 - 20.0).abs() < 0.1);
        // ELIPI: the larger picked axis becomes the major along the inclination.
        let inclined = build(
            Construct::EllipseInclined,
            &[p(0., 0.), p(0., 5.), p(4., 0.), p(0., 12.)],
            0.0,
            &picks,
        )
        .unwrap();
        let (x0, x1, y0, y1) = extent(&inclined);
        assert!((y1 - y0 - 24.0).abs() < 0.1 && (x1 - x0 - 8.0).abs() < 0.1);
    }

    #[test]
    fn circles_arcs_and_polygons_go_through_their_points() {
        let picks = picks_nothing();
        let two = build(Construct::CircleTwoPoints, &[p(0., 0.), p(10., 0.)], 0.0, &picks).unwrap();
        assert!(on_circle(&two, p(5., 0.), 5.0));
        let three =
            build(Construct::CircleThreePoints, &[p(0., 0.), p(10., 0.), p(5., 5.)], 0.0, &picks)
                .unwrap();
        assert!(on_circle(&three, p(5., 0.), 5.0));
        let diameter = build(Construct::CircleDiameter, &[p(1., 1.)], 8.0, &picks).unwrap();
        assert!(on_circle(&diameter, p(1., 1.), 4.0));
        let hexagon = build(Construct::RegularPolygon, &[p(0., 0.), p(10., 0.)], 6.0, &picks).unwrap();
        assert_eq!(hexagon.len(), 6);
        assert!(on_circle(&hexagon, p(0., 0.), 10.0));
        // Counter-clockwise on screen from east to north is a quarter circle.
        let quarter =
            build(Construct::ArcCentre, &[p(0., 0.), p(10., 0.), p(0., -10.)], 0.0, &picks).unwrap();
        assert!(on_circle(&quarter, p(0., 0.), 10.0));
        assert!(quarter.iter().flatten().all(|q| q.y <= 0.01 && q.x >= -0.01));
        let wedge = build(Construct::Wedge, &[p(0., 0.), p(10., 0.), p(0., -10.)], 0.0, &picks).unwrap();
        assert_eq!(wedge.len(), quarter.len() + 2);
        let ellipse =
            build(Construct::Ellipse, &[p(0., 0.), p(20., 0.), p(3., 10.)], 0.0, &picks).unwrap();
        let (low, high) = ellipse
            .iter()
            .flatten()
            .fold((f32::MAX, f32::MIN), |(lo, hi), q| (lo.min(q.y), hi.max(q.y)));
        assert!((low + 10.0).abs() < 0.1 && (high - 10.0).abs() < 0.1);
        assert!(build(Construct::Polygon, &[p(0., 0.), p(1., 0.)], 0.0, &picks).is_none());
        let triangle = build(Construct::Polygon, &[p(0., 0.), p(1., 0.), p(1., 1.)], 0.0, &picks);
        assert_eq!(triangle.unwrap().len(), 3);
        let chained = build(
            Construct::ChainedArcs,
            &[p(0., 0.), p(10., 0.), p(20., 10.)],
            0.0,
            &picks,
        )
        .unwrap();
        // The arc continues the first line's direction: centre straight below its start.
        assert!(on_circle(&chained[1..], p(10., 10.), 10.0));
    }

    #[test]
    fn splines_start_and_end_at_their_end_points() {
        let picks = picks_nothing();
        let control = [p(0., 0.), p(10., 20.), p(20., 0.), p(30., 20.)];
        for kind in [
            Construct::Bezier,
            Construct::Spline { closed: false },
            Construct::ParabolicSpline { closed: false },
        ] {
            let curve = build(kind, &control, 0.0, &picks).unwrap();
            assert!(curve[0][0].distance(control[0]) < 0.01, "{kind:?}");
            assert!(curve.last().unwrap()[1].distance(control[3]) < 0.01, "{kind:?}");
        }
        let ring = build(Construct::Spline { closed: true }, &control, 0.0, &picks).unwrap();
        assert!(ring[0][0].distance(ring.last().unwrap()[1]) < 0.01);
    }

    #[test]
    fn lines_touch_and_stand_square_to_what_was_picked() {
        let circles = [(p(0., 0.), 10.0), (p(100., 0.), 10.0), (p(50., 80.), 10.0)];
        let circle =
            |q: Pos2| circles.iter().copied().find(|(c, r)| (c.distance(q) - r).abs() < 2.0);
        let segment = |_: Pos2| Some([p(0., 0.), p(100., 0.)]);
        let picks = Picks { circle: &circle, segment: &segment };
        let tangent = build(Construct::Tangent, &[p(0., -10.), p(100., -10.)], 0.0, &picks).unwrap();
        assert!((tangent[0][0].y + 10.0).abs() < 0.01 && (tangent[0][1].y + 10.0).abs() < 0.01);
        let square = build(Construct::Perpendicular, &[p(30., 0.), p(40., 50.)], 0.0, &picks).unwrap();
        assert_eq!(square[0], [p(40., 50.), p(40., 0.)]);
        let touching = build(
            Construct::CircleTangentThree,
            &[p(10., 0.), p(90., 0.), p(50., 70.)],
            0.0,
            &picks,
        )
        .unwrap();
        let (centre, radius) =
            circumcircle(touching[0][0], touching[10][0], touching[30][0]).unwrap();
        for (c, r) in circles {
            assert!((c.distance(centre) - (r + radius)).abs() < 0.5);
        }
    }

    #[test]
    fn corners_are_rounded_and_cut_where_the_lines_meet() {
        let first = [p(0., 0.), p(100., 0.)];
        let second = [p(100., 0.), p(100., 100.)];
        let (a, b, arc) = round_corner(first, second, 10.0, false).unwrap();
        assert_eq!(a, [p(0., 0.), p(90., 0.)]);
        assert!(b[1].distance(p(100., 10.)) < 0.01);
        assert!(on_circle(&arc, p(90., 10.), 10.0));
        let (_, _, cut) = round_corner(first, second, 10.0, true).unwrap();
        assert_eq!(cut.len(), 1);
    }
}
