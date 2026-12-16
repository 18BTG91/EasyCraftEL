//! Toolbar icons extracted from EasyEL's ECWLANG.DLL by tools/extract_icons.py.
use eframe::egui;
use std::collections::HashMap;

#[cfg(feature = "inbyggd-easyel")]
fn pack() -> &'static [u8] {
    include_bytes!("../../../assets/icons.bin")
}

/// Without EasyEL's files built in: the icons read from the installed EasyEL's
/// ECWLANG.DLL when first wanted.
#[cfg(not(feature = "inbyggd-easyel"))]
fn pack() -> &'static [u8] {
    static PACK: std::sync::OnceLock<Vec<u8>> = std::sync::OnceLock::new();
    PACK.get_or_init(|| crate::easyel_files::file("ECWLANG.DLL").map(extract).unwrap_or_default())
}

/// A resource name or number.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
enum Key {
    Id(u32),
    Name(String),
}

/// Every resource in a Windows DLL by (type, name), the first language of each,
/// in the DLL's order.
fn resources(data: &[u8]) -> Option<Vec<((Key, Key), &[u8])>> {
    let u16_at = |at: usize| Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?));
    let u32_at = |at: usize| Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?));
    let pe = u32_at(0x3c)? as usize;
    let sections = usize::from(u16_at(pe + 6)?);
    let optional_size = usize::from(u16_at(pe + 20)?);
    let optional = pe + 24;
    let directories = optional + if u16_at(optional)? == 0x10b { 96 } else { 112 };
    let resource_rva = u32_at(directories + 16)?;
    let mut table = Vec::new();
    for index in 0..sections {
        let at = optional + optional_size + index * 40 + 8;
        let (virtual_size, address, raw_size, raw) = (u32_at(at)?, u32_at(at + 4)?, u32_at(at + 8)?, u32_at(at + 12)?);
        table.push((address, virtual_size.max(raw_size), raw));
    }
    let offset = |rva: u32| {
        table
            .iter()
            .find(|(address, size, _)| (*address..address.saturating_add(*size)).contains(&rva))
            .map(|(address, _, raw)| (rva - address + raw) as usize)
    };
    let base = offset(resource_rva)?;
    let name = |value: u32| -> Option<Key> {
        if value & 0x8000_0000 == 0 {
            return Some(Key::Id(value));
        }
        let at = base + (value & 0x7fff_ffff) as usize;
        let length = usize::from(u16_at(at)?);
        let units: Vec<u16> = data
            .get(at + 2..at + 2 + 2 * length)?
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        Some(Key::Name(String::from_utf16_lossy(&units)))
    };
    let entries = |at: usize| -> Option<Vec<(Key, usize)>> {
        let count = usize::from(u16_at(at + 12)?) + usize::from(u16_at(at + 14)?);
        (0..count)
            .map(|index| {
                let entry = at + 16 + 8 * index;
                Some((name(u32_at(entry)?)?, (u32_at(entry + 4)? & 0x7fff_ffff) as usize))
            })
            .collect()
    };
    let mut found = Vec::new();
    for (kind, types) in entries(base)? {
        for (key, languages) in entries(base + types)? {
            if let Some((_, leaf)) = entries(base + languages)?.into_iter().next() {
                let (rva, size) = (u32_at(base + leaf)?, u32_at(base + leaf + 4)? as usize);
                let start = offset(rva)?;
                found.push(((kind.clone(), key), data.get(start..start + size)?));
            }
        }
    }
    Some(found)
}

/// The group's image nearest 24 px, as RGBA.
fn group_image(found: &HashMap<(Key, Key), &[u8]>, group: &[u8]) -> Option<image::RgbaImage> {
    let count = usize::from(u16::from_le_bytes(group.get(4..6)?.try_into().ok()?));
    let mut best: Option<((i32, i32), [u8; 14])> = None;
    for index in 0..count {
        let entry: [u8; 14] = group.get(6 + 14 * index..20 + 14 * index)?.try_into().ok()?;
        let width = if entry[0] == 0 { 256 } else { i32::from(entry[0]) };
        let bits = i32::from(u16::from_le_bytes([entry[6], entry[7]]));
        let score = ((width - 24).abs(), -bits);
        if best.as_ref().is_none_or(|(old, _)| score < *old) {
            best = Some((score, entry));
        }
    }
    let (_, entry) = best?;
    let id = u32::from(u16::from_le_bytes([entry[12], entry[13]]));
    let image = found.get(&(Key::Id(3), Key::Id(id)))?;
    // A one-image .ico around it.
    let mut ico = vec![0, 0, 1, 0, 1, 0];
    ico.extend_from_slice(&entry[..8]);
    ico[9] = 0;
    ico.extend_from_slice(&u32::try_from(image.len()).ok()?.to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());
    ico.extend_from_slice(image);
    // 32-bit pictures carry their own alpha, soft edges and all; the AND mask
    // is not applied to them.
    if let Some(picture) = argb_dib(image) {
        return Some(picture);
    }
    Some(image::load_from_memory_with_format(&ico, image::ImageFormat::Ico).ok()?.to_rgba8())
}

/// A 32-bit uncompressed icon bitmap (BITMAPINFOHEADER, height doubled for the
/// mask, rows bottom-up in BGRA) as RGBA.
fn argb_dib(bytes: &[u8]) -> Option<image::RgbaImage> {
    let u32_at = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    let header = u32_at(0)? as usize;
    let bits = u16::from_le_bytes(bytes.get(14..16)?.try_into().ok()?);
    if header < 40 || bits != 32 || u32_at(16)? != 0 {
        return None;
    }
    let width = u32_at(4)?;
    let height = i32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?).unsigned_abs() / 2;
    let row = width as usize * 4;
    let pixels = bytes.get(header..header + row * height as usize)?;
    let mut picture = image::RgbaImage::new(width, height);
    for (y, line) in pixels.chunks_exact(row).enumerate() {
        for (x, p) in line.chunks_exact(4).enumerate() {
            picture.put_pixel(x as u32, height - 1 - y as u32, image::Rgba([p[2], p[1], p[0], p[3]]));
        }
    }
    Some(picture)
}

/// EasyEL's toolbar icons from its ECWLANG.DLL, in the pack format of
/// assets/icons.bin: u16 name length, upper-case name without its 24/32/48 size,
/// u8 width, u8 height, RGBA.
pub fn extract(dll: &[u8]) -> Vec<u8> {
    let Some(ordered) = resources(dll) else { return Vec::new() };
    let mut found: HashMap<(Key, Key), &[u8]> = HashMap::new();
    for (key, bytes) in &ordered {
        found.insert(key.clone(), bytes);
    }
    let mut chosen: std::collections::BTreeMap<String, (u8, String)> = std::collections::BTreeMap::new();
    for ((kind, key), _) in &ordered {
        let (Key::Id(14), Key::Name(key)) = (kind, key) else { continue };
        let upper = key.to_uppercase();
        let base = ["24", "32", "48"]
            .iter()
            .find_map(|size| upper.strip_suffix(size))
            .unwrap_or(&upper)
            .to_string();
        let rank = if upper == format!("{base}24") { 0 } else if upper == base { 1 } else { 2 };
        if chosen.get(&base).is_none_or(|(old, _)| rank < *old) {
            chosen.insert(base, (rank, key.clone()));
        }
    }
    let mut output = Vec::new();
    for (base, (_, key)) in chosen {
        let Some(group) = found.get(&(Key::Id(14), Key::Name(key))) else { continue };
        let Some(image) = group_image(&found, group) else { continue };
        let (Ok(width), Ok(height), Ok(length)) =
            (u8::try_from(image.width()), u8::try_from(image.height()), u16::try_from(base.len()))
        else {
            continue;
        };
        output.extend_from_slice(&length.to_le_bytes());
        output.extend_from_slice(base.as_bytes());
        output.extend_from_slice(&[width, height]);
        output.extend_from_slice(image.as_raw());
    }
    output
}

/// Name (upper case, e.g. `GEMENSAM_ZOOMIN`), size and RGBA pixels of each icon.
fn entries() -> impl Iterator<Item = (&'static str, [usize; 2], &'static [u8])> {
    let mut bytes = pack();
    std::iter::from_fn(move || {
        let length = u16::from_le_bytes(bytes.get(..2)?.try_into().ok()?) as usize;
        let name = std::str::from_utf8(bytes.get(2..2 + length)?).ok()?;
        let rest = bytes.get(2 + length..)?;
        let size = [usize::from(*rest.first()?), usize::from(*rest.get(1)?)];
        let pixels = rest.get(2..2 + size[0] * size[1] * 4)?;
        bytes = &rest[2 + pixels.len()..];
        Some((name, size, pixels))
    })
}

#[derive(Default)]
pub struct Icons {
    textures: HashMap<String, Option<egui::TextureHandle>>,
}

impl Icons {
    pub fn get(&mut self, ctx: &egui::Context, name: &str) -> Option<egui::TextureHandle> {
        let name = name.to_ascii_uppercase();
        self.textures
            .entry(name.clone())
            .or_insert_with(|| {
                let (_, size, pixels) = entries().find(|(entry, _, _)| *entry == name)?;
                let image = egui::ColorImage::from_rgba_unmultiplied(size, pixels);
                Some(ctx.load_texture(name, image, egui::TextureOptions::LINEAR))
            })
            .clone()
    }
}

#[cfg(all(test, feature = "inbyggd-easyel"))]
#[test]
fn icons_read_from_easyel_match_the_built_in_ones() {
    let dll = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("EasyEL Demo/ECWLANG.DLL");
    let Ok(dll) = std::fs::read(dll) else { return };
    let ours = extract(&dll);
    let names = |mut bytes: &[u8]| {
        let mut names = Vec::new();
        while bytes.len() > 4 {
            let length = usize::from(u16::from_le_bytes([bytes[0], bytes[1]]));
            let size = usize::from(bytes[2 + length]) * usize::from(bytes[3 + length]) * 4;
            names.push(String::from_utf8_lossy(&bytes[2..2 + length]).into_owned());
            bytes = &bytes[4 + length + size..];
        }
        names
    };
    assert_eq!(names(&ours), names(pack()));
    let sizes = |mut bytes: &[u8]| {
        let mut all = Vec::new();
        while bytes.len() > 4 {
            let length = usize::from(u16::from_le_bytes([bytes[0], bytes[1]]));
            let (w, h) = (bytes[2 + length], bytes[3 + length]);
            all.push((String::from_utf8_lossy(&bytes[2..2 + length]).into_owned(), w, h));
            bytes = &bytes[4 + length + usize::from(w) * usize::from(h) * 4..];
        }
        all
    };
    let odd: Vec<_> = sizes(&ours).into_iter().zip(sizes(pack())).filter(|(a, b)| a != b).collect();
    assert!(odd.is_empty(), "{odd:?}");
    assert_eq!(ours.len(), pack().len());
    // Pixel by pixel; a fully transparent pixel's colour does not show.
    let pixels = |bytes: &'static [u8]| {
        let mut bytes = bytes;
        let mut all = Vec::new();
        while bytes.len() > 4 {
            let length = usize::from(u16::from_le_bytes([bytes[0], bytes[1]]));
            let size = usize::from(bytes[2 + length]) * usize::from(bytes[3 + length]) * 4;
            all.extend(bytes[4 + length..4 + length + size].chunks_exact(4).map(|p| [p[0], p[1], p[2], p[3]]));
            bytes = &bytes[4 + length + size..];
        }
        all
    };
    let ours: &'static [u8] = Box::leak(ours.into_boxed_slice());
    let differing: Vec<_> = pixels(ours)
        .into_iter()
        .zip(pixels(pack()))
        .filter(|(a, b)| a != b && !(a[3] == 0 && b[3] == 0))
        .collect();
    assert!(differing.is_empty(), "{} pixels differ, e.g. {:?}", differing.len(), &differing[..differing.len().min(5)]);
}

#[cfg(all(test, feature = "inbyggd-easyel"))]
#[test]
fn every_toolbar_icon_is_in_the_pack() {
    let names: Vec<_> = entries().map(|(name, _, _)| name).collect();
    assert!(names.len() > 500);
    for toolbar in crate::easyel_menu::toolbars() {
        for button in toolbar.buttons {
            assert!(names.contains(&button.icon.as_str()), "{}", button.icon);
        }
    }
}
