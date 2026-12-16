//! "Skapa PDF" (PDFOUT) and Skriv ut: the drawing's pages as vector PDF pages,
//! black on white (or in colour), each fitted to an A3 landscape sheet. Texts use Helvetica with WinAnsi encoding so
//! Swedish letters print; embedded pictures go in as RGB images.
use super::{Mark, bitmap, geometry};
use eframe::egui::{Pos2, Rect, Vec2};
use std::fmt::Write as _;

const PAGE: [f32; 2] = [1190.55, 841.89];
/// Skrivarmarginal when none is given: 10 mm.
const MARGIN_MM: f32 = 10.0;

fn pdf_string(text: &str) -> String {
    let mut out = String::from("(");
    for c in text.chars() {
        match c {
            '(' | ')' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if (c as u32) < 256 && c >= ' ' => {
                let byte = c as u32;
                if byte < 128 {
                    out.push(c);
                } else {
                    let _ = write!(out, "\\{byte:03o}");
                }
            }
            _ => out.push('?'),
        }
    }
    out.push(')');
    out
}

/// Färginställning PDF (PDFOUTOPT) and the Print dialog's choices.
#[derive(Clone, Default)]
pub struct Options {
    /// Färg / gråskala: dark green lines and the objects' own colours, instead of black.
    pub color: bool,
    /// Normal line width in points (0.5 when not given).
    pub line_width: f32,
    /// Använd linjetjocklek: a width in millimetres per colour (None: the drawing
    /// colour).
    pub widths: Vec<(Option<[u8; 3]>, f32)>,
    /// Skrivarmarginal: the space left outside the drawing on each side, in mm.
    pub margin: f32,
    /// Tiling: per page, the part of the drawing it shows (clipped), instead of all
    /// of it.
    pub views: Vec<Option<Rect>>,
}

impl Options {
    pub fn new(color: bool, line_width: f32) -> Self {
        Self { color, line_width, widths: Vec::new(), margin: MARGIN_MM, views: Vec::new() }
    }

    /// The width for an object of `color`, in points.
    fn width_for(&self, color: Option<[u8; 3]>, normal: f32) -> f32 {
        self.widths
            .iter()
            .find(|(key, _)| *key == color)
            .map_or(normal, |(_, mm)| (mm * 72.0 / 25.4).max(0.05))
    }
}

#[cfg(test)]
pub fn export<'a>(marks: impl Iterator<Item = &'a Mark>) -> Vec<u8> {
    export_with(marks, Options::new(false, 0.5))
}

/// The PDF file for `marks`: one page.
#[cfg(test)]
pub fn export_with<'a>(marks: impl Iterator<Item = &'a Mark>, options: Options) -> Vec<u8> {
    let page: Vec<&Mark> = marks.collect();
    export_pages(&[page], &options)
}

/// One page's content stream and its pictures (width, height, RGB).
fn page_content(marks: &[&Mark], options: &Options, view: Option<Rect>) -> (String, Vec<(usize, usize, Vec<u8>)>) {
    let ink = if options.color { "0 0.45 0" } else { "0 0 0" };
    let line_width = if options.line_width > 0.0 { options.line_width } else { 0.5 };
    let (fill_ink, normal) = (format!("{ink} rg"), line_width.clamp(0.05, 5.0));
    let all: Vec<geometry::Shapes> = marks.iter().map(|mark| geometry::shapes(mark)).collect();
    let bounds = view.unwrap_or_else(|| {
        all.iter()
            .filter_map(geometry::Shapes::bounds)
            .reduce(Rect::union)
            .unwrap_or(Rect::from_min_size(Pos2::ZERO, Vec2::splat(100.0)))
    });
    let size = bounds.size().max(Vec2::splat(1e-3));
    let margin = options.margin.clamp(0.0, 80.0) * 72.0 / 25.4;
    let scale = ((PAGE[0] - 2.0 * margin) / size.x).min((PAGE[1] - 2.0 * margin) / size.y);
    let offset = Vec2::new((PAGE[0] - size.x * scale) / 2.0, (PAGE[1] - size.y * scale) / 2.0);
    // Drawing y grows downwards, PDF y upwards.
    let at = |point: Pos2| {
        let x = (point.x - bounds.min.x) * scale + offset.x;
        let y = PAGE[1] - ((point.y - bounds.min.y) * scale + offset.y);
        (x, y)
    };

    let mut content = format!("{ink} RG {fill_ink} {normal:.2} w 1 J 1 j\n");
    // A tile shows only its part: what reaches outside is cut off.
    if view.is_some() {
        let ((x0, y0), (x1, y1)) = (at(bounds.min), at(bounds.max));
        let _ = writeln!(content, "{x0:.2} {y1:.2} {:.2} {:.2} re W n", x1 - x0, y0 - y1);
    }
    let mut images: Vec<(usize, usize, Vec<u8>)> = Vec::new();
    for shapes in &all {
        // Använd linjetjocklek: this object's colour decides its width.
        let width = options.width_for(shapes.color, normal);
        if width != normal {
            let _ = writeln!(content, "{width:.2} w");
        }
        for (rect, bmp) in &shapes.images {
            let Some((width, height, rgba)) = bitmap::decode(bmp) else {
                continue;
            };
            let rgb: Vec<u8> = rgba.chunks_exact(4).flat_map(|pixel| [pixel[0], pixel[1], pixel[2]]).collect();
            let (x, y) = at(Pos2::new(rect.min.x, rect.max.y));
            let _ = writeln!(
                content,
                "q {:.2} 0 0 {:.2} {x:.2} {y:.2} cm /Im{} Do Q",
                rect.width() * scale,
                rect.height() * scale,
                images.len()
            );
            images.push((width, height, rgb));
        }
        for outline in &shapes.masks {
            for (index, point) in outline.iter().enumerate() {
                let (x, y) = at(*point);
                let _ = write!(content, "{x:.2} {y:.2} {} ", if index == 0 { "m" } else { "l" });
            }
            // White paper hides what the mask covers.
            let _ = writeln!(content, "h 1 g f {fill_ink}");
        }
        // Markering område is a light grey area.
        let area = shapes.style == "area";
        if area && !shapes.fills.is_empty() {
            content.push_str("0.85 g\n");
        }
        for outline in &shapes.fills {
            for (index, point) in outline.iter().enumerate() {
                let (x, y) = at(*point);
                let _ = write!(content, "{x:.2} {y:.2} {} ", if index == 0 { "m" } else { "l" });
            }
            content.push_str("h f\n");
        }
        if area && !shapes.fills.is_empty() {
            let _ = writeln!(content, "{fill_ink}");
        }
        // Stamledning is a thicker line; dashes follow the line style.
        let style = match shapes.style {
            "stam" => "S3",
            "dash" => "[3 1.5] 0 d\n",
            "center" => "[6 1.5 1 1.5] 0 d\n",
            _ => "",
        };
        if style == "S3" {
            let _ = writeln!(content, "{:.2} w", width * 3.0);
        } else {
            content.push_str(style);
        }
        // Ändra färg på allt: objects with a colour of their own, in a colour PDF.
        let own = shapes.color.filter(|_| options.color);
        if let Some([r, g, b]) = own {
            let (r, g, b) = (f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0);
            let _ = writeln!(content, "{r:.3} {g:.3} {b:.3} RG");
        }
        // Pennbredd: the object's own line width, at the drawing's scale.
        let pen = shapes.pen * scale;
        if pen > width {
            let _ = writeln!(content, "{pen:.2} w");
        }
        for [a, b] in &shapes.segments {
            let ((x1, y1), (x2, y2)) = (at(*a), at(*b));
            let _ = writeln!(content, "{x1:.2} {y1:.2} m {x2:.2} {y2:.2} l S");
        }
        for &(centre, radius) in &shapes.circles {
            let (cx, cy) = at(centre);
            let r = radius * scale;
            let k = r * 0.552_284_8;
            let _ = writeln!(
                content,
                "{:.2} {cy:.2} m {:.2} {:.2} {:.2} {:.2} {cx:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {cy:.2} c \
                 {:.2} {:.2} {:.2} {:.2} {cx:.2} {:.2} c {:.2} {:.2} {:.2} {:.2} {:.2} {cy:.2} c S",
                cx + r,
                cx + r,
                cy + k,
                cx + k,
                cy + r,
                cy + r,
                cx - k,
                cy + r,
                cx - r,
                cy + k,
                cx - r,
                cx - r,
                cy - k,
                cx - k,
                cy - r,
                cy - r,
                cx + k,
                cy - r,
                cx + r,
                cy - k,
                cx + r,
            );
        }
        if !style.is_empty() || pen > width || width != normal {
            let _ = writeln!(content, "{normal:.2} w [] 0 d");
        }
        if own.is_some() {
            let _ = writeln!(content, "{ink} RG");
        }
        for (index, (start, height, text)) in shapes.texts.iter().enumerate() {
            let size = (height * scale).max(0.5);
            let angle = if index == 0 { shapes.text_angle } else { 0.0 };
            let (sin, cos) = angle.to_radians().sin_cos();
            for (line, row) in text.lines().zip(0..) {
                // Later lines run down the text's own direction.
                let down = row as f32 * height * 1.2;
                let (x, y) = at(*start + Vec2::new(sin * down, cos * down));
                if angle == 0.0 {
                    let _ = writeln!(content, "BT /F1 {size:.2} Tf {x:.2} {y:.2} Td {} Tj ET", pdf_string(line));
                } else {
                    let _ = writeln!(
                        content,
                        "BT /F1 {size:.2} Tf {cos:.4} {sin:.4} {:.4} {cos:.4} {x:.2} {y:.2} Tm {} Tj ET",
                        -sin,
                        pdf_string(line)
                    );
                }
            }
        }
    }
    (content, images)
}

/// The PDF file with one A3 page for each list of objects (the drawing's pages).
pub fn export_pages(pages: &[Vec<&Mark>], options: &Options) -> Vec<u8> {
    // Objects: 1 catalog, 2 pages, 3 font, then per page: page, content, pictures.
    let mut objects: Vec<Vec<u8>> = vec![
        Vec::new(),
        Vec::new(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec(),
    ];
    let mut kids = Vec::new();
    let pages: Vec<&[&Mark]> = if pages.is_empty() { vec![&[]] } else { pages.iter().map(Vec::as_slice).collect() };
    for (number, marks) in pages.into_iter().enumerate() {
        let (content, images) = page_content(marks, options, options.views.get(number).copied().flatten());
        let page = objects.len() + 1;
        let first_image = page + 2;
        let image_refs: String =
            (0..images.len()).map(|index| format!("/Im{index} {} 0 R ", first_image + index)).collect();
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << /Font << /F1 3 0 R >> /XObject << {image_refs}>> >> /Contents {} 0 R >>",
                PAGE[0],
                PAGE[1],
                page + 1
            )
            .into_bytes(),
        );
        let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
        stream.extend(content.as_bytes());
        stream.extend(b"\nendstream");
        objects.push(stream);
        for (width, height, rgb) in images {
            let mut image = format!(
                "<< /Type /XObject /Subtype /Image /Width {width} /Height {height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Length {} >>\nstream\n",
                rgb.len()
            )
            .into_bytes();
            image.extend(rgb);
            image.extend(b"\nendstream");
            objects.push(image);
        }
        kids.push(page);
    }
    objects[0] = b"<< /Type /Catalog /Pages 2 0 R >>".to_vec();
    let kid_refs: Vec<String> = kids.iter().map(|kid| format!("{kid} 0 R")).collect();
    objects[1] = format!("<< /Type /Pages /Kids [{}] /Count {} >>", kid_refs.join(" "), kids.len()).into_bytes();

    let mut file = b"%PDF-1.4\n%\xe5\xe4\xf6\n".to_vec();
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(file.len());
        file.extend(format!("{} 0 obj\n", index + 1).as_bytes());
        file.extend(object);
        file.extend(b"\nendobj\n");
    }
    let xref = file.len();
    let mut table = format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1);
    for offset in offsets {
        let _ = writeln!(table, "{offset:010} 00000 n ");
    }
    let _ = write!(table, "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objects.len() + 1);
    file.extend(table.as_bytes());
    file
}

#[cfg(test)]
#[test]
fn pages_and_line_widths_per_colour() {
    use super::Tool;
    let wire = Mark::new(Tool::Wire, [0., 0.], [100., 50.]);
    let mut blue = Mark::new(Tool::Wire, [0., 10.], [100., 10.]);
    blue.color = Some([0, 0, 255]);
    let options = Options { widths: vec![(Some([0, 0, 255]), 0.35)], ..Options::new(false, 0.5) };
    let file = export_pages(&[vec![&wire], vec![&wire, &blue]], &options);
    let text = String::from_utf8_lossy(&file);
    assert!(text.contains("/Count 2"));
    assert!(text.contains("/Kids [4 0 R 6 0 R]"));
    // 0.35 mm is 0.99 points.
    assert!(text.contains("0.99 w"), "{text}");
}

#[cfg(test)]
#[test]
fn pdf_has_valid_cross_reference_and_swedish_text() {
    use super::Tool;
    let mut text = Mark::new(Tool::Text, [0., 0.], [40., -10.]);
    text.text = "Kök (Å)".into();
    let marks = [
        Mark::new(Tool::Wire, [0., 0.], [100., 50.]),
        Mark::new(Tool::Circle, [50., 50.], [60., 50.]),
        text,
    ];
    let file = export(marks.iter());
    let find = |needle: &[u8]| {
        file.windows(needle.len())
            .position(|window| window == needle)
    };
    assert!(file.starts_with(b"%PDF-1.4"));
    assert!(
        find(b"(K\\366k \\(\\305\\))").is_some(),
        "Swedish letters as WinAnsi octal escapes"
    );
    // startxref points at the xref table, and every object offset points at "n 0 obj".
    let tail = String::from_utf8(file[find(b"startxref\n").unwrap() + 10..].to_vec()).unwrap();
    let start: usize = tail.lines().next().unwrap().parse().unwrap();
    assert!(file[start..].starts_with(b"xref"));
    let table = String::from_utf8(file[start..].to_vec()).unwrap();
    for (index, entry) in table.lines().skip(3).take(5).enumerate() {
        let offset: usize = entry[..10].parse().unwrap();
        assert!(file[offset..].starts_with(format!("{} 0 obj", index + 1).as_bytes()));
    }
}

/// Importera PDF (PDFIN): the lines and curves of a PDF's pages in millimetres,
/// y downwards, the first page's top at 0. Texts and pictures are left out.
pub fn import(bytes: &[u8]) -> Result<Vec<[Pos2; 2]>, String> {
    if !bytes.starts_with(b"%PDF") {
        return Err("Filen är ingen PDF".into());
    }
    let height = media_box_height(bytes).unwrap_or(PAGE[1]);
    let mut segments = Vec::new();
    let mut at = 0;
    while let Some(found) = find(&bytes[at..], b"stream") {
        let keyword = at + found;
        at = keyword + 6;
        // "endstream" contains "stream": skip it.
        if keyword >= 3 && &bytes[keyword - 3..keyword] == b"end" {
            continue;
        }
        let mut start = at;
        if bytes.get(start) == Some(&b'\r') {
            start += 1;
        }
        if bytes.get(start) == Some(&b'\n') {
            start += 1;
        }
        let Some(length) = find(&bytes[start..], b"endstream") else { break };
        let data = &bytes[start..start + length];
        let dictionary_start = bytes[..keyword].windows(3).rposition(|window| window == b"obj").unwrap_or(0);
        let dictionary = String::from_utf8_lossy(&bytes[dictionary_start..keyword]);
        at = start + length;
        if ["/Image", "/Length1", "/Length2", "/FontFile", "/XRef", "/ObjStm", "/Metadata"]
            .iter()
            .any(|key| dictionary.contains(key))
        {
            continue;
        }
        let content = if dictionary.contains("/FlateDecode") {
            match miniz_oxide::inflate::decompress_to_vec_zlib(data) {
                Ok(content) => content,
                Err(_) => continue,
            }
        } else if dictionary.contains("/Filter") {
            continue;
        } else {
            data.to_vec()
        };
        segments.extend(content_lines(&content));
    }
    let millimetre = 25.4 / 72.0;
    Ok(segments
        .into_iter()
        .map(|segment| segment.map(|p| Pos2::new(p.x * millimetre, (height - p.y) * millimetre)))
        .collect())
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|window| window == needle)
}

fn media_box_height(bytes: &[u8]) -> Option<f32> {
    let at = find(bytes, b"/MediaBox")?;
    let text = String::from_utf8_lossy(&bytes[at..(at + 80).min(bytes.len())]);
    let inside = text.split('[').nth(1)?.split(']').next()?;
    let numbers: Vec<f32> = inside.split_whitespace().filter_map(|word| word.parse().ok()).collect();
    (numbers.len() == 4).then(|| numbers[3] - numbers[1])
}

/// The stroked and filled paths of a content stream, in PDF points (y up).
fn content_lines(content: &[u8]) -> Vec<[Pos2; 2]> {
    type Matrix = [f32; 6];
    let apply = |m: &Matrix, x: f32, y: f32| Pos2::new(m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
    let multiply = |a: &Matrix, b: &Matrix| -> Matrix {
        [
            a[0] * b[0] + a[1] * b[2],
            a[0] * b[1] + a[1] * b[3],
            a[2] * b[0] + a[3] * b[2],
            a[2] * b[1] + a[3] * b[3],
            a[4] * b[0] + a[5] * b[2] + b[4],
            a[4] * b[1] + a[5] * b[3] + b[5],
        ]
    };
    let mut matrix: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let mut saved: Vec<Matrix> = Vec::new();
    let mut numbers: Vec<f32> = Vec::new();
    let mut path: Vec<[Pos2; 2]> = Vec::new();
    let mut current = Pos2::ZERO;
    let mut subpath_start = Pos2::ZERO;
    let mut segments = Vec::new();
    let mut in_text = false;
    let mut index = 0;
    let curve = |path: &mut Vec<[Pos2; 2]>, p0: Pos2, p1: Pos2, p2: Pos2, p3: Pos2| {
        let mut previous = p0;
        for step in 1..=8 {
            let t = step as f32 / 8.0;
            let s = 1.0 - t;
            let point = (p0.to_vec2() * s * s * s
                + p1.to_vec2() * 3.0 * s * s * t
                + p2.to_vec2() * 3.0 * s * t * t
                + p3.to_vec2() * t * t * t)
                .to_pos2();
            path.push([previous, point]);
            previous = point;
        }
    };
    while index < content.len() {
        let byte = content[index];
        match byte {
            b'%' => {
                while index < content.len() && content[index] != b'\n' && content[index] != b'\r' {
                    index += 1;
                }
                continue;
            }
            b'(' => {
                let mut depth = 0;
                while index < content.len() {
                    match content[index] {
                        b'\\' => index += 1,
                        b'(' => depth += 1,
                        b')' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    index += 1;
                }
                index += 1;
                continue;
            }
            b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' => {
                // Hex strings, arrays and names carry nothing for the lines.
                if byte == b'<' && content.get(index + 1) != Some(&b'<') {
                    while index < content.len() && content[index] != b'>' {
                        index += 1;
                    }
                }
                if byte == b'/' {
                    index += 1;
                    while index < content.len() && !b" \t\r\n/[]()<>{}%".contains(&content[index]) {
                        index += 1;
                    }
                    continue;
                }
                index += 1;
                continue;
            }
            _ if byte.is_ascii_whitespace() => {
                index += 1;
                continue;
            }
            _ => {}
        }
        let start = index;
        while index < content.len() && !content[index].is_ascii_whitespace() && !b"/[]()<>{}%".contains(&content[index]) {
            index += 1;
        }
        let word = &content[start..index];
        if let Some(number) = std::str::from_utf8(word).ok().and_then(|text| text.parse::<f32>().ok()) {
            numbers.push(number);
            continue;
        }
        let n = |back: usize| numbers.len().checked_sub(back).map(|at| numbers[at]).unwrap_or(0.0);
        match word {
            b"BT" => in_text = true,
            b"ET" => in_text = false,
            _ if in_text => {}
            b"q" => saved.push(matrix),
            b"Q" => matrix = saved.pop().unwrap_or(matrix),
            b"cm" => {
                let m = [n(6), n(5), n(4), n(3), n(2), n(1)];
                matrix = multiply(&m, &matrix);
            }
            b"m" => {
                current = apply(&matrix, n(2), n(1));
                subpath_start = current;
            }
            b"l" => {
                let next = apply(&matrix, n(2), n(1));
                path.push([current, next]);
                current = next;
            }
            b"c" => {
                let (p1, p2, p3) = (apply(&matrix, n(6), n(5)), apply(&matrix, n(4), n(3)), apply(&matrix, n(2), n(1)));
                curve(&mut path, current, p1, p2, p3);
                current = p3;
            }
            b"v" => {
                let (p2, p3) = (apply(&matrix, n(4), n(3)), apply(&matrix, n(2), n(1)));
                curve(&mut path, current, current, p2, p3);
                current = p3;
            }
            b"y" => {
                let (p1, p3) = (apply(&matrix, n(4), n(3)), apply(&matrix, n(2), n(1)));
                curve(&mut path, current, p1, p3, p3);
                current = p3;
            }
            b"re" => {
                let (x, y, w, h) = (n(4), n(3), n(2), n(1));
                let corners = [(x, y), (x + w, y), (x + w, y + h), (x, y + h), (x, y)].map(|(x, y)| apply(&matrix, x, y));
                path.extend(corners.windows(2).map(|pair| [pair[0], pair[1]]));
                current = corners[0];
                subpath_start = current;
            }
            b"h" => {
                if current != subpath_start {
                    path.push([current, subpath_start]);
                }
                current = subpath_start;
            }
            b"S" | b"s" | b"f" | b"F" | b"f*" | b"B" | b"B*" | b"b" | b"b*" => {
                if matches!(word, b"s" | b"b" | b"b*") && current != subpath_start {
                    path.push([current, subpath_start]);
                }
                segments.append(&mut path);
            }
            b"n" => path.clear(),
            _ => {}
        }
        numbers.clear();
    }
    segments.retain(|[a, b]| a != b && a.x.is_finite() && b.y.is_finite());
    segments
}

#[test]
fn imported_pdf_lines_come_back_in_millimetres() {
    let marks = [super::Mark::new(super::Tool::Wire, [0., 0.], [100., 0.])];
    let pdf = export_with(marks.iter(), Options::default());
    let lines = import(&pdf).unwrap();
    assert!(!lines.is_empty());
    let longest = lines.iter().map(|[a, b]| a.distance(*b)).fold(0.0, f32::max);
    assert!(longest > 10.0, "{lines:?}");
    let raw = b"%PDF-1.4\n1 0 obj << /Length 40 >> stream\n10 10 m 82 10 l S 0 0 72 72 re f\nendstream endobj /MediaBox [0 0 72 72]";
    let lines = import(raw).unwrap();
    assert_eq!(lines.len(), 5);
    assert!((lines[0][1].x - 82.0 * 25.4 / 72.0).abs() < 0.01 && (lines[0][0].y - 62.0 * 25.4 / 72.0).abs() < 0.01, "{lines:?}");
}

#[cfg(test)]
#[test]
fn the_printer_margin_is_left_round_the_drawing() {
    use super::Tool;
    let wire = Mark::new(Tool::Wire, [0., 0.], [100., 0.]);
    let page = |margin: f32| {
        let options = Options { margin, ..Options::new(false, 0.5) };
        String::from_utf8_lossy(&export_pages(&[vec![&wire]], &options)).into_owned()
    };
    // 10 mm is 28.35 points from the left edge, 30 mm 85.04.
    assert!(page(10.0).contains("28.35 "), "{}", page(10.0));
    assert!(page(30.0).contains("85.04 "));
}

#[cfg(test)]
#[test]
fn a_tile_shows_its_part_cut_off() {
    use super::Tool;
    let wire = Mark::new(Tool::Wire, [0., 0.], [200., 100.]);
    let left = Rect::from_min_max(Pos2::new(0., 0.), Pos2::new(100., 100.));
    let options = Options { views: vec![Some(left)], ..Options::new(false, 0.5) };
    let text = String::from_utf8_lossy(&export_pages(&[vec![&wire]], &options)).into_owned();
    assert!(text.contains(" re W n"), "{text}");
}
