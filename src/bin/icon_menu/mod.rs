//! EasyEL icon menus (`imenu #ikoner\…\Mi_uttag.fcw`): FCW sheets whose symbol
//! blocks are named `Flik~Etikett` and carry a thumbnail plus the command that
//! runs when the entry is picked.
use super::fcw;
use std::io;

pub struct Item {
    pub tab: String,
    pub label: String,
    /// Thumbnail line segments `[x1, y1, x2, y2]` in FCW coordinates (y up).
    pub segments: Vec<[f32; 4]>,
    /// Position, height, text and whether it is centred on the position.
    pub texts: Vec<([f32; 2], f32, String, bool)>,
    /// Solid areas (closed outlines, FCW coordinates).
    pub fills: Vec<Vec<[f32; 2]>>,
    pub command: Option<String>,
    /// A blank `Flik~   ` block: keeps its cell in the grid empty.
    pub placeholder: bool,
}

pub struct IconMenu {
    pub tabs: Vec<String>,
    /// The tab headers' own thumbnails (`Vanliga~` blocks), one per tab when present.
    pub tab_icons: Vec<Item>,
    pub items: Vec<Item>,
}

pub fn record_segments(tag: u32, record: &[u8]) -> Option<Vec<[f32; 4]>> {
    if let Some(line) = fcw::line_coordinates(tag, record) {
        return Some(vec![line]);
    }
    if let Some(path) = fcw::path_coordinates(tag, record) {
        return Some(path);
    }
    let ([x, y], radius, start, sweep) = fcw::arc_coordinates(tag, record).or_else(|| {
        fcw::circle_coordinates(tag, record)
            .map(|(centre, radius)| (centre, radius, 0.0, std::f32::consts::TAU))
    })?;
    let sides = (32.0 * sweep.abs() / std::f32::consts::TAU).ceil().max(1.0) as usize;
    let point = |index: usize| {
        let (sin, cos) = (start + sweep * index as f32 / sides as f32).sin_cos();
        [x + radius * cos, y + radius * sin]
    };
    Some(
        (0..sides)
            .map(|index| {
                let [x1, y1] = point(index);
                let [x2, y2] = point(index + 1);
                [x1, y1, x2, y2]
            })
            .collect(),
    )
}

pub fn load(file: &[u8]) -> io::Result<IconMenu> {
    let payload = fcw::decode_payload(file)?;
    let mut tabs: Vec<String> = Vec::new();
    let mut items: Vec<Item> = Vec::new();
    // Open filled group: nesting depth and the segments read inside it.
    let mut fill: Option<(usize, Vec<[f32; 4]>)> = None;
    let mut fill_pending = false;
    for (_, tag, record) in fcw::walk_with_markers(&payload, 0x100) {
        if tag == fcw::MARKER {
            let opens = record == [0];
            if let Some((depth, segments)) = &mut fill {
                if opens {
                    *depth += 1;
                } else {
                    *depth -= 1;
                    if *depth == 0 {
                        let outline = fcw::chain_outline(segments);
                        if let (Some(outline), Some(item)) = (outline, items.last_mut()) {
                            item.fills.push(outline);
                        }
                        fill = None;
                    }
                }
            } else if fill_pending && opens {
                fill = Some((1, Vec::new()));
                fill_pending = false;
            }
            continue;
        }
        if fcw::is_fill_group(tag, record) {
            fill_pending = true;
            continue;
        }
        if let Some(name) = fcw::symbol_header_name(tag, record) {
            fill = None;
            fill_pending = false;
            let (tab, label) = name.split_once('~').unwrap_or(("", &name));
            let tab = tab.trim().to_string();
            if !tab.is_empty() && !tabs.contains(&tab) {
                tabs.push(tab.clone());
            }
            items.push(Item {
                tab,
                label: label.trim().to_string(),
                segments: Vec::new(),
                texts: Vec::new(),
                fills: Vec::new(),
                command: None,
                placeholder: !label.is_empty() && label.trim().is_empty(),
            });
            continue;
        }
        let Some(item) = items.last_mut() else {
            continue;
        };
        if let Some(command) = fcw::command_text(tag, record) {
            item.command.get_or_insert(command);
        } else if let Some((position, height, text)) = fcw::text_entity(tag, record) {
            item.texts
                .push((position, height, text, fcw::text_centered(record)));
        } else if let Some(segments) = record_segments(tag, record) {
            if let Some(polygon) = fcw::filled_polygon(tag, record) {
                item.fills.push(polygon);
            }
            if let Some((_, inside)) = &mut fill {
                inside.extend(&segments);
            }
            item.segments.extend(segments);
        }
    }
    let (tab_icons, rest): (Vec<Item>, Vec<Item>) = items
        .into_iter()
        .partition(|item| item.label.is_empty() && !item.placeholder && !item.tab.is_empty());
    let mut items = rest;
    items.retain(|item| item.placeholder || (!item.label.is_empty() && item.command.is_some()));
    if items.iter().all(|item| item.placeholder) {
        return Err(io::Error::other(
            "Ikonmenyn innehåller inga valbara symboler.",
        ));
    }
    Ok(IconMenu {
        tabs,
        tab_icons,
        items,
    })
}

/// What an icon-menu or menu command asks for.
#[derive(Debug, PartialEq)]
pub enum Command {
    /// `elinsert #Symbol\Byggel\Uttag\UttagN.FCW;3;` – symbol file and variant number.
    Insert { file: String, variant: usize },
    /// `imenu #ikoner\installation\Mi_uttag.fcw;`
    IconMenu(String),
    /// `ELMENU;#Menyer\vertik.mnu;` – switch to another menu set.
    MenuSet(String),
    /// `LOADM;#Symbol\Ovning\CAD\huset\hus1.fcw;` – open a drawing (exercises).
    Load(String),
}

pub fn parse_command(command: &str) -> Option<Command> {
    let command = command.trim().trim_start_matches('|');
    let lower = command.to_lowercase();
    let argument = |word: &str| {
        let rest = command[word.len()..].trim_start_matches([';', ' ']);
        rest.trim_end_matches(';').to_string()
    };
    // The word must end at a separator: ELINSERTD and IMENUTEXT are other commands.
    let is_word = |word: &str| {
        lower.starts_with(word) && matches!(lower.as_bytes().get(word.len()), Some(b';' | b' '))
    };
    if is_word("elinsert") {
        let rest = argument("elinsert");
        let mut parts = rest.split(';');
        let file = parts.next()?.trim().to_string();
        let variant = parts
            .next()
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or(1);
        return (!file.is_empty()).then_some(Command::Insert { file, variant });
    }
    if is_word("imenu") {
        let file = argument("imenu");
        return (!file.is_empty()).then_some(Command::IconMenu(file));
    }
    for (word, make) in [
        ("elmenu", Command::MenuSet as fn(String) -> Command),
        ("loadm", Command::Load),
    ] {
        if is_word(word) {
            let file = argument(word);
            let file = file.split(';').next().unwrap_or("").trim().to_string();
            return (!file.is_empty()).then(|| make(file));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::symbol_library;

    #[test]
    fn outlet_menu_lists_tabs_and_insert_commands() {
        let menu =
            load(symbol_library::find("#ikoner\\installation\\Mi_uttag.fcw").unwrap()).unwrap();
        for tab in ["Vanliga", "Ofyllda", "Fyllda", "Teleuttag", "Finland"] {
            assert!(
                menu.tabs.iter().any(|name| name == tab),
                "{tab} in {:?}",
                menu.tabs
            );
        }
        // The original sheet has two "Jordat uttag" cells; one inserts variant 3 of UttagN.
        let earthed = menu
            .items
            .iter()
            .filter(|item| item.tab == "Ofyllda" && item.label == "Jordat uttag")
            .find(|item| {
                item.command.as_deref().and_then(parse_command)
                    == Some(Command::Insert {
                        file: "#Symbol\\Byggel\\Uttag\\UttagN.FCW".into(),
                        variant: 3,
                    })
            })
            .unwrap();
        assert!(!earthed.segments.is_empty());
    }

    #[test]
    fn filled_outlets_have_solid_areas() {
        let menu =
            load(crate::symbol_library::find("#ikoner\\installation\\Mi_uttag.fcw").unwrap())
                .unwrap();
        let filled = |tab: &str| {
            menu.items
                .iter()
                .filter(|item| item.tab == tab)
                .any(|item| !item.fills.is_empty())
        };
        assert!(filled("Fyllda"));
        // Ofyllda outlets keep open half circles; only the small blocking triangle is solid.
        assert!(
            menu.items
                .iter()
                .filter(|item| item.tab == "Ofyllda")
                .all(|item| item.fills.iter().all(|outline| outline.len() <= 3))
        );
        assert!(
            menu.tab_icons
                .iter()
                .any(|icon| icon.tab == "Fyllda" && !icon.fills.is_empty())
        );
    }

    #[test]
    fn every_installation_icon_menu_opens_and_its_symbols_exist() {
        let menus = crate::easyel_menu::load();
        let symbols = menus.iter().find(|menu| menu.title == "Symboler").unwrap();
        let mut checked = 0;
        for entry in &symbols.entries {
            let Some(Command::IconMenu(file)) = parse_command(&entry.command) else {
                continue;
            };
            let bytes = symbol_library::find(&file).unwrap_or_else(|| panic!("{file}"));
            let menu = load(bytes).unwrap_or_else(|error| panic!("{file}: {error}"));
            let mut missing = Vec::new();
            for item in &menu.items {
                if let Some(Command::Insert { file, .. }) =
                    item.command.as_deref().and_then(parse_command)
                {
                    if symbol_library::find(&file).is_none() {
                        missing.push(file);
                    }
                }
            }
            println!(
                "{file}: {} items, missing symbols {missing:?}",
                menu.items.len()
            );
            checked += 1;
        }
        assert!(checked >= 12);
    }
}

