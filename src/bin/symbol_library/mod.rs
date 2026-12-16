// The packs build.rs makes of EasyEL's folders, built in; or, in the build
// for handing out, the same packs read from the installed EasyEL.
#[cfg(feature = "inbyggd-easyel")]
pub fn built_in_symbols() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/symbol-library.bin"))
}
#[cfg(feature = "inbyggd-easyel")]
pub fn built_in_icon_menus() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/icon-menus.bin"))
}
#[cfg(feature = "inbyggd-easyel")]
pub fn built_in_menus() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/menus.bin"))
}
#[cfg(feature = "inbyggd-easyel")]
pub fn built_in_frames() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/frames.bin"))
}
#[cfg(feature = "inbyggd-easyel")]
pub fn built_in_context_menus() -> &'static [u8] {
    include_bytes!(concat!(env!("OUT_DIR"), "/context-menus.bin"))
}

#[cfg(not(feature = "inbyggd-easyel"))]
pub fn built_in_symbols() -> &'static [u8] {
    crate::easyel_files::pack("Symbol", &["fcw"], &[])
}
#[cfg(not(feature = "inbyggd-easyel"))]
pub fn built_in_icon_menus() -> &'static [u8] {
    crate::easyel_files::pack("ikoner", &["fcw"], &[])
}
#[cfg(not(feature = "inbyggd-easyel"))]
pub fn built_in_menus() -> &'static [u8] {
    crate::easyel_files::pack("Menyer", &["mnu"], &[("ovningar.mnu", "Symbol/Ovning/ovningar.mnu")])
}
#[cfg(not(feature = "inbyggd-easyel"))]
pub fn built_in_frames() -> &'static [u8] {
    crate::easyel_files::pack("Ritramar", &["fct", "fcw", "txt", "lyr"], &[])
}
#[cfg(not(feature = "inbyggd-easyel"))]
pub fn built_in_context_menus() -> &'static [u8] {
    crate::easyel_files::pack("ikoner", &["cmn"], &[])
}

pub fn entries() -> impl Iterator<Item = (&'static str, &'static [u8])> {
    unpack(built_in_symbols())
}

/// EasyEL icon menus (`imenu #ikoner\…`), keyed by their path below `ikoner/`.
pub fn icon_menus() -> impl Iterator<Item = (&'static str, &'static [u8])> {
    unpack(built_in_icon_menus())
}

/// EasyEL menu files (`ELMENU;#Menyer\vertik.mnu;`), keyed by their path below `menyer/`.
pub fn menu_files() -> impl Iterator<Item = (&'static str, &'static [u8])> {
    unpack(built_in_menus())
}

/// EasyEL's drawing frames (`Ritramar`): paths like `Stående A3.FCT`,
/// `IWizard/Extra/A3 (med vikmarkeringar).FCT`, with their `.txt` and `.lyr` files.
pub fn frame_files() -> impl Iterator<Item = (&'static str, &'static [u8])> {
    unpack(built_in_frames())
}

/// A frame folder file by its EasyEL path (`#Ritramar\IWizard\Lager\Standard.lyr`).
pub fn find_frame_file(reference: &str) -> Option<&'static [u8]> {
    let path = reference.trim().trim_start_matches('#').replace('\\', "/").to_lowercase();
    let wanted = path.strip_prefix("ritramar/").unwrap_or(&path);
    frame_files().find(|(name, _)| name.to_lowercase() == wanted).map(|(_, bytes)| bytes)
}

/// A toolbar button's right-click menu by its EasyEL path, e.g. `#ikoner\cmenu\trim.cmn`.
pub fn find_context_menu(reference: &str) -> Option<&'static [u8]> {
    let path = reference
        .trim()
        .trim_start_matches('#')
        .replace('\\', "/")
        .to_lowercase();
    let wanted = path.strip_prefix("ikoner/").unwrap_or(&path);
    unpack(built_in_context_menus())
    .find(|(name, _)| name.to_lowercase() == wanted)
    .map(|(_, bytes)| bytes)
}

/// Finds a menu file by an EasyEL path such as `#Menyer\fler\TillfalligEl.mnu`.
pub fn find_menu(reference: &str) -> Option<&'static [u8]> {
    let path = reference.trim().trim_start_matches('#').replace('\\', "/");
    let wanted = path
        .split_once('/')
        .filter(|(folder, _)| folder.eq_ignore_ascii_case("menyer"))
        .map_or(path.as_str(), |(_, rest)| rest)
        .to_lowercase();
    menu_files()
        .find(|(name, _)| name.to_lowercase() == wanted)
        .map(|(_, bytes)| bytes)
}

/// Finds a file by an EasyEL path such as `#Symbol\Byggel\Uttag\UttagN.FCW` or
/// `#ikoner\installation\Mi_uttag.fcw`; the extension may be left out.
pub fn find(reference: &str) -> Option<&'static [u8]> {
    let path = reference.trim().trim_start_matches('#').replace('\\', "/");
    let (folder, rest) = path.split_once('/')?;
    let mut wanted = rest.to_lowercase();
    if !wanted.ends_with(".fcw") {
        wanted.push_str(".fcw");
    }
    let matches = |(name, _): &(&str, &[u8])| name.to_lowercase() == wanted;
    if folder.eq_ignore_ascii_case("ikoner") {
        icon_menus().find(matches)
    } else {
        entries().find(matches)
    }
    .map(|(_, bytes)| bytes)
}

fn unpack(mut bytes: &'static [u8]) -> impl Iterator<Item = (&'static str, &'static [u8])> {
    std::iter::from_fn(move || {
        let name_len = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?) as usize;
        let data_len = u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?) as usize;
        let (name, rest) = bytes.get(8..)?.split_at_checked(name_len)?;
        let (data, rest) = rest.split_at_checked(data_len)?;
        bytes = rest;
        Some((std::str::from_utf8(name).ok()?, data))
    })
}

#[cfg(test)]
#[test]
fn embeds_complete_demo_symbol_catalog() {
    let entries: Vec<_> = entries().collect();
    assert_eq!(entries.len(), 1751);
    let (_, bytes) = entries
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("Elektronik/Passiva/Resistor.FCW"))
        .unwrap();
    assert_eq!(
        super::fcw_import::symbol_variants(bytes).unwrap()[0]
            .segments
            .len(),
        6
    );
}

#[cfg(test)]
#[test]
fn reports_geometry_coverage_for_entire_catalog() {
    let (mut complete, mut partial, mut unreadable) = (0, 0, 0);
    let mut failures = std::collections::BTreeMap::new();
    let mut skipped_tags = std::collections::BTreeMap::new();
    let mut path_examples = std::collections::BTreeMap::new();
    let mut text_examples = std::collections::BTreeMap::new();
    let mut no_groups = 0;
    let mut no_groups_examples = Vec::new();
    for (name, bytes) in entries() {
        if let Ok(payload) = super::fcw::decode_payload(bytes) {
            let groups: Vec<_> = super::fcw::entity_groups(&payload).collect();
            if groups.is_empty() {
                no_groups += 1;
                if no_groups_examples.len() < 5 {
                    no_groups_examples.push(name);
                }
            }
            for group in groups {
                for (_, tag, record) in super::fcw::records_at(&payload[..group.end], group.start) {
                    if tag & 0x00ff_ffff == 5 && record.len() == 62 {
                        text_examples
                            .entry([record[28], record[29]])
                            .or_insert((name, record[28..].to_vec()));
                    }
                    if tag & 0x00ff_ffff == 3 && record.len() == 58 {
                        path_examples
                            .entry([record[40], record[41]])
                            .or_insert((name, record[38..].to_vec()));
                    }
                    if super::fcw::line_coordinates(tag, record).is_none()
                        && super::fcw::path_coordinates(tag, record).is_none()
                        && super::fcw::circle_coordinates(tag, record).is_none()
                        && super::fcw::arc_coordinates(tag, record).is_none()
                    {
                        *skipped_tags
                            .entry((tag & 0x00ff_ffff, record.len()))
                            .or_insert(0) += 1;
                    }
                }
            }
        }
        match super::fcw_import::symbol_variants(bytes) {
            Ok(variants) if variants.iter().all(|variant| variant.skipped == 0) => complete += 1,
            Ok(_) => partial += 1,
            Err(error) => {
                unreadable += 1;
                *failures.entry(error.to_string()).or_insert(0) += 1;
            }
        }
    }
    println!(
        "files without skipped records: {complete}, with skipped records: {partial}, no readable geometry: {unreadable}"
    );
    assert_eq!(complete + partial + unreadable, 1751);
    for (reason, count) in failures {
        println!("{count}: {reason}");
    }
    println!("Polyline examples: {path_examples:02x?}");
    println!("Text examples: {text_examples:02x?}");
    println!("{no_groups} files without recognised groups, examples: {no_groups_examples:?}");
    let mut tags: Vec<_> = skipped_tags.into_iter().collect();
    tags.sort_unstable_by_key(|(_, count)| std::cmp::Reverse(*count));
    println!(
        "Most frequent skipped record types and sizes: {:?}",
        &tags[..tags.len().min(12)]
    );
}
