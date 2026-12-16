//! EasyEL's walls: a centre line with a thickness, drawn as two faces that join
//! the walls they meet, and the points a new wall attaches to.
use eframe::egui::{Pos2, Vec2};

/// One wall: its centre line and thickness (mm).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall {
    pub a: Pos2,
    pub b: Pos2,
    pub thickness: f32,
}

fn closest_on_segment(point: Pos2, [a, b]: [Pos2; 2]) -> Pos2 {
    let d = b - a;
    let t = ((point - a).dot(d) / d.length_sq().max(f32::EPSILON)).clamp(0.0, 1.0);
    a + d * t
}

/// How far each face of one end of `wall` reaches past the end, and whether the
/// end is open (gets a cap). `outward` points away from the wall at that end.
fn end_extensions(index: usize, walls: &[Wall], end: Pos2, outward: Vec2, normal: Vec2) -> ([f32; 2], bool) {
    let half = walls[index].thickness / 2.0;
    for (other_index, other) in walls.iter().enumerate() {
        if other_index == index {
            continue;
        }
        let other_half = other.thickness / 2.0;
        let foot = closest_on_segment(end, [other.a, other.b]);
        if foot.distance(end) > other_half.max(half) * 0.5 + 0.5 {
            continue;
        }
        let at_corner = [other.a, other.b].iter().any(|p| p.distance(end) <= half.max(other_half));
        if at_corner {
            // L: the face on the other wall's side stops at its face, the other goes round.
            let far = if other.a.distance(end) < other.b.distance(end) { other.b } else { other.a };
            let towards = (far - end).normalized();
            let along = outward.dot((other.b - other.a).normalized()).abs();
            if along > 0.9 {
                // Straight on: the walls continue each other.
                return ([0.0, 0.0], false);
            }
            let face = |side: f32| if (normal * side).dot(towards) > 0.0 { -other_half } else { other_half };
            return ([face(1.0), face(-1.0)], false);
        }
        // T: both faces stop at the other wall's face.
        return ([-other_half, -other_half], false);
    }
    ([0.0, 0.0], true)
}

/// The lines that draw wall `index`: two faces, and a cap at each open end.
pub fn outline(index: usize, walls: &[Wall]) -> Vec<[Pos2; 2]> {
    let wall = walls[index];
    let length = wall.a.distance(wall.b);
    if length < 1e-3 {
        return Vec::new();
    }
    let along = (wall.b - wall.a) / length;
    let normal = Vec2::new(-along.y, along.x);
    let half = wall.thickness / 2.0;
    let (start, start_open) = end_extensions(index, walls, wall.a, -along, normal);
    let (end, end_open) = end_extensions(index, walls, wall.b, along, normal);
    let mut lines = Vec::new();
    for (side, slot) in [(1.0, 0), (-1.0, 1)] {
        let offset = normal * half * side;
        lines.push([wall.a + offset - along * start[slot], wall.b + offset + along * end[slot]]);
    }
    if start_open {
        lines.push([wall.a + normal * half, wall.a - normal * half]);
    }
    if end_open {
        lines.push([wall.b + normal * half, wall.b - normal * half]);
    }
    lines
}

/// The point on the nearest wall's centre line, when the pointer is on or near it.
pub fn attach(walls: &[Wall], cursor: Pos2, reach: f32) -> Option<Pos2> {
    walls
        .iter()
        .map(|wall| closest_on_segment(cursor, [wall.a, wall.b]))
        .zip(walls)
        .map(|(foot, wall)| (foot.distance(cursor) - wall.thickness / 2.0, foot))
        .filter(|(distance, _)| *distance <= reach)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, foot)| foot)
}

/// The centre line of a wall whose left face (`side` −1), centre (0) or right face (1)
/// runs from `a` to `b`.
pub fn centre_line(a: Pos2, b: Pos2, thickness: f32, side: i8) -> [Pos2; 2] {
    let along = (b - a).normalized();
    if !along.x.is_finite() {
        return [a, b];
    }
    let normal = Vec2::new(-along.y, along.x);
    let shift = normal * (thickness / 2.0) * f32::from(side);
    [a + shift, b + shift]
}

/// Yttervägg: the four walls of a room whose inner (`inner`) or outer face is `rect`.
pub fn room(min: Pos2, max: Pos2, thickness: f32, inner: bool) -> Vec<[Pos2; 2]> {
    let grow = if inner { thickness / 2.0 } else { -thickness / 2.0 };
    let (min, max) = (min - Vec2::splat(grow), max + Vec2::splat(grow));
    let corners = [min, Pos2::new(max.x, min.y), max, Pos2::new(min.x, max.y)];
    (0..4).map(|index| [corners[index], corners[(index + 1) % 4]]).collect()
}

/// Dörrar och fönster: what goes in an opening.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opening {
    Door,
    DoubleDoor,
    GarageDoor,
    Window,
    Hole,
}

impl Opening {
    /// In the order EasyEL's dialog shows them.
    pub const ALL: [(Opening, &'static str, f32); 5] = [
        (Opening::Hole, "Öppning", 900.0),
        (Opening::Door, "Dörr", 900.0),
        (Opening::DoubleDoor, "Dubbeldörr", 1500.0),
        (Opening::Window, "Fönster", 1200.0),
        (Opening::GarageDoor, "Garagedörr", 2400.0),
    ];
}

fn arc(centre: Pos2, from: Pos2, to: Pos2) -> Vec<[Pos2; 2]> {
    let radius = centre.distance(from);
    let start = (from - centre).angle();
    let mut sweep = (to - centre).angle() - start;
    while sweep > std::f32::consts::PI {
        sweep -= std::f32::consts::TAU;
    }
    while sweep < -std::f32::consts::PI {
        sweep += std::f32::consts::TAU;
    }
    let steps = 16;
    (0..steps)
        .map(|step| {
            let at = |k: usize| centre + Vec2::angled(start + sweep * k as f32 / steps as f32) * radius;
            [at(step), at(step + 1)]
        })
        .collect()
}

/// The lines of an opening from `a` to `b` on a wall's centre line. Doors swing to
/// the `side` (+1 or −1 along the wall's left normal) from the hinge at `a` or `b`.
pub fn opening_lines(kind: Opening, a: Pos2, b: Pos2, thickness: f32, side: f32, hinge_at_a: bool, angle: f32) -> Vec<[Pos2; 2]> {
    let width = a.distance(b);
    if width < 1e-3 {
        return Vec::new();
    }
    let along = (b - a) / width;
    let normal = Vec2::new(-along.y, along.x) * side.signum();
    let half = thickness / 2.0;
    let leaf = |hinge: Pos2, towards: Vec2, length: f32| {
        let hinge = hinge + normal * half;
        let theta = angle.clamp(1.0, 180.0).to_radians();
        let open = hinge + (towards * theta.cos() + normal * theta.sin()) * length;
        let closed = hinge + towards * length;
        let mut lines = vec![[hinge, open]];
        lines.extend(arc(hinge, open, closed));
        lines
    };
    match kind {
        Opening::Door if hinge_at_a => leaf(a, along, width),
        Opening::Door => leaf(b, -along, width),
        Opening::DoubleDoor => {
            let mut lines = leaf(a, along, width / 2.0);
            lines.extend(leaf(b, -along, width / 2.0));
            lines
        }
        // The door across the opening; its open position is `garage_outline`.
        Opening::GarageDoor => vec![[a - normal * half * 0.6, b - normal * half * 0.6]],
        Opening::Window => {
            // The frame across the wall and two panes in it.
            let n = Vec2::new(-along.y, along.x) * half;
            let pane = n * 0.25;
            vec![[a + n, b + n], [a - n, b - n], [a + n, a - n], [b + n, b - n], [a + pane, b + pane], [a - pane, b - pane]]
        }
        Opening::Hole => Vec::new(),
    }
}

/// Garagedörr: the open door as a dashed box inside, as deep as the opening is wide.
pub fn garage_outline(a: Pos2, b: Pos2, side: f32) -> Vec<[Pos2; 2]> {
    let width = a.distance(b);
    let along = (b - a) / width.max(1e-3);
    let inward = Vec2::new(-along.y, along.x) * -side.signum() * width;
    vec![[a, a + inward], [a + inward, b + inward], [b + inward, b]]
}

/// `wall` with the part between fractions `from` and `to` of its length taken out.
pub fn split(wall: Wall, from: f32, to: f32) -> Vec<Wall> {
    let (low, high) = (from.min(to).clamp(0.0, 1.0), from.max(to).clamp(0.0, 1.0));
    let at = |t: f32| wall.a + (wall.b - wall.a) * t;
    let mut pieces = Vec::new();
    if low > 1e-4 {
        pieces.push(Wall { a: wall.a, b: at(low), ..wall });
    }
    if high < 1.0 - 1e-4 {
        pieces.push(Wall { a: at(high), b: wall.b, ..wall });
    }
    pieces
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f32, y: f32) -> Pos2 {
        Pos2::new(x, y)
    }

    fn has(lines: &[[Pos2; 2]], a: Pos2, b: Pos2) -> bool {
        lines.iter().any(|[p, q]| (p.distance(a) < 0.01 && q.distance(b) < 0.01) || (p.distance(b) < 0.01 && q.distance(a) < 0.01))
    }

    #[test]
    fn walls_have_faces_caps_and_joined_corners() {
        // A lone wall: two faces and two caps.
        let lone = [Wall { a: p(0., 0.), b: p(1000., 0.), thickness: 100.0 }];
        let lines = outline(0, &lone);
        assert_eq!(lines.len(), 4);
        assert!(has(&lines, p(0., 50.), p(1000., 50.)) && has(&lines, p(0., -50.), p(1000., -50.)));
        // An L: the outer face goes round the corner, the inner stops at the other wall.
        let corner = [
            Wall { a: p(0., 0.), b: p(1000., 0.), thickness: 100.0 },
            Wall { a: p(1000., 0.), b: p(1000., 1000.), thickness: 100.0 },
        ];
        let first = outline(0, &corner);
        assert_eq!(first.len(), 3, "{first:?}");
        assert!(has(&first, p(0., -50.), p(1050., -50.)), "{first:?}");
        assert!(has(&first, p(0., 50.), p(950., 50.)), "{first:?}");
        // A T: both faces of the joining wall stop at the through wall's face.
        let tee = [
            Wall { a: p(0., 0.), b: p(1000., 0.), thickness: 100.0 },
            Wall { a: p(500., 0.), b: p(500., 800.), thickness: 100.0 },
        ];
        let joining = outline(1, &tee);
        assert!(has(&joining, p(450., 50.), p(450., 800.)) || has(&joining, p(550., 50.), p(550., 800.)), "{joining:?}");
        assert_eq!(joining.len(), 3);
        // Attaching, faces and rooms.
        assert_eq!(attach(&lone, p(300., 70.), 30.0), Some(p(300., 0.)));
        assert_eq!(attach(&lone, p(300., 200.), 30.0), None);
        assert_eq!(centre_line(p(0., 0.), p(100., 0.), 20.0, 1), [p(0., 10.), p(100., 10.)]);
        // A door in the gap: leaf and swing arc on the chosen side.
        let door = opening_lines(Opening::Door, p(0., 0.), p(900., 0.), 100.0, 1.0, true, 90.0);
        assert!(has(&door, p(0., 50.), p(0., 950.)), "{:?}", &door[..1]);
        assert_eq!(door.len(), 17);
        assert_eq!(opening_lines(Opening::Window, p(0., 0.), p(1000., 0.), 100.0, 1.0, true, 90.0).len(), 6);
        assert_eq!(garage_outline(p(0., 0.), p(1000., 0.), 1.0)[1], [p(0., -1000.), p(1000., -1000.)]);
        let pieces = split(lone[0], 0.2, 0.5);
        assert_eq!(pieces.len(), 2);
        assert_eq!((pieces[0].b, pieces[1].a), (p(200., 0.), p(500., 0.)));
        let inside = room(p(0., 0.), p(400., 300.), 100.0, true);
        assert_eq!(inside[0], [p(-50., -50.), p(450., -50.)]);
    }
}
