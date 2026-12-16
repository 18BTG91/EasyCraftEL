pub struct Menu {
    pub title: String,
    pub entries: Vec<Entry>,
}

pub struct Entry {
    pub label: String,
    pub command: String,
    pub depth: usize,
    pub submenu: bool,
    /// Text after the tab in the original label, such as `^O`, `F7` or `LL`.
    pub shortcut: String,
}

/// One toolbar button from the `#nn,Ikon:[Tips]kommando` lines.
pub struct Button {
    pub id: u32,
    pub icon: String,
    pub tooltip: String,
    pub command: String,
    /// The command in `{…}`, run on right click in EasyEL.
    pub alternate: Option<String>,
}

pub struct Toolbar {
    pub id: u32,
    pub buttons: Vec<Button>,
}

/// The installation menu set EasyEL starts with.
pub fn installation_source() -> String {
    #[cfg(feature = "inbyggd-easyel")]
    let bytes: Option<&[u8]> = Some(include_bytes!("Ecw32.mnu"));
    #[cfg(not(feature = "inbyggd-easyel"))]
    let bytes = crate::easyel_files::file("Ecw32.mnu");
    bytes.map(decode).unwrap_or_default()
}

/// Menu files are UTF-8 or Windows-1252 (Latin-1 covers its Swedish letters).
pub fn decode(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec())
        .unwrap_or_else(|error| error.as_bytes().iter().copied().map(char::from).collect())
}

/// A right-click menu (`.cmn`): `Label<TAB>shortcut:|command` lines, with
/// `--------:` as separators (an empty command).
pub fn context_menu(bytes: &[u8]) -> Vec<Entry> {
    decode(bytes)
        .lines()
        .filter_map(|line| {
            let (label, command) = line.split_once(':')?;
            let (label, shortcut) = label.split_once('\t').unwrap_or((label, ""));
            let separator = label.trim().chars().all(|c| c == '-') && !label.trim().is_empty();
            Some(Entry {
                label: if separator {
                    String::new()
                } else {
                    label.trim().to_string()
                },
                command: command.trim().to_string(),
                depth: 0,
                submenu: false,
                shortcut: shortcut.trim().to_string(),
            })
        })
        .collect()
}

/// EasyEL's exercise menu (`Symbol\Ovning\ovningar.mnu`) as the "Övn" menu.
pub fn exercises() -> Option<Menu> {
    let bytes = crate::symbol_library::find_menu("ovningar.mnu")?;
    let mut menus = load_from(&format!("Övn:\n{}", decode(bytes)));
    (!menus.is_empty()).then(|| menus.remove(0))
}

/// Toolbars defined after the menus: `#399,EasyEL ikoner:` (left) and
/// `#99,EasyEL zoom:` (right) in the installation menu file.
#[cfg(test)]
pub fn toolbars() -> Vec<Toolbar> {
    toolbars_from(&installation_source())
}

pub fn toolbars_from(source: &str) -> Vec<Toolbar> {
    let mut toolbars: Vec<Toolbar> = Vec::new();
    for line in source.lines() {
        let Some(rest) = line.strip_prefix('#') else {
            continue;
        };
        let Some((id, rest)) = rest.split_once(',') else {
            continue;
        };
        let Ok(id) = id.trim().parse::<u32>() else {
            continue;
        };
        let Some((name, definition)) = rest.split_once(':') else {
            continue;
        };
        if let Some(definition) = definition.strip_prefix('[') {
            let Some((tooltip, command)) = definition.split_once(']') else {
                continue;
            };
            let (alternate, command) = match command
                .strip_prefix('{')
                .and_then(|command| command.split_once('}'))
            {
                Some((alternate, command)) => (Some(alternate.to_string()), command),
                None => (None, command),
            };
            if let Some(toolbar) = toolbars.last_mut() {
                toolbar.buttons.push(Button {
                    id,
                    icon: name.trim().to_ascii_uppercase(),
                    tooltip: tooltip.trim().to_string(),
                    command: command.trim().to_string(),
                    alternate,
                });
            }
        } else {
            toolbars.push(Toolbar {
                id,
                buttons: Vec::new(),
            });
        }
    }
    toolbars
}

#[cfg(test)]
pub fn load() -> Vec<Menu> {
    load_from(&installation_source())
}

pub fn load_from(source: &str) -> Vec<Menu> {
    let mut menus: Vec<Menu> = Vec::new();
    for line in source.lines() {
        let Some((label, command)) = line.split_once(':') else {
            continue;
        };
        let title = label.split('\t').next().unwrap_or("").trim();
        if title.starts_with('#') {
            break;
        }
        if title.is_empty() || title.starts_with('!') {
            continue;
        }
        if !label.starts_with(char::is_whitespace)
            && command.trim().is_empty()
            && !title.ends_with('>')
            && !title.starts_with('-')
        {
            menus.push(Menu {
                // "Arkiv(I)": the letter shows which menu is active, as in EasyEL.
                title: title.to_string(),
                entries: Vec::new(),
            });
        } else if let Some(menu) = menus.last_mut() {
            menu.entries.push(Entry {
                label: title.trim_end_matches('>').replace("&&", "&"),
                command: command
                    .trim()
                    .trim_start_matches(['|', '~'])
                    .to_ascii_uppercase(),
                depth: label.bytes().take_while(|byte| *byte == b' ').count(),
                submenu: title.ends_with('>'),
                shortcut: label
                    .split_once('\t')
                    .map_or("", |(_, shortcut)| shortcut)
                    .trim()
                    .to_string(),
            });
        }
    }
    menus
}

#[cfg(test)]
#[test]
fn original_snap_commands_belong_to_installation_submenu() {
    let menus = load();
    let settings = menus
        .iter()
        .find(|menu| menu.title == "Inställning")
        .unwrap();
    let index = settings
        .entries
        .iter()
        .position(|entry| entry.label == "Stegavstånd (Snap)")
        .unwrap();
    assert!(settings.entries[index].submenu);
    assert_eq!(
        settings.entries[index + 1].command.trim_end_matches(';'),
        "STEG1001"
    );
    assert!(settings.entries[index + 1].depth > settings.entries[index].depth);
}

#[cfg(test)]
#[test]
fn reads_left_and_right_toolbars_with_original_icons() {
    let toolbars = toolbars();
    let right = toolbars.iter().find(|toolbar| toolbar.id == 99).unwrap();
    let zoom_in = &right.buttons[0];
    assert_eq!(zoom_in.icon, "GEMENSAM_ZOOMIN");
    assert_eq!(zoom_in.command, "~ZIN;2;");
    assert_eq!(zoom_in.alternate.as_deref(), Some("~ZOUT;2;"));
    let left = toolbars.iter().find(|toolbar| toolbar.id == 399).unwrap();
    assert_eq!(left.buttons[0].tooltip, "Sök symbol");
    assert!(
        left.buttons
            .iter()
            .any(|button| button.icon == "INSTALLATION_MI4")
    );
    let open = load()
        .into_iter()
        .flat_map(|menu| menu.entries)
        .find(|entry| entry.command == "OPEN;")
        .unwrap();
    assert_eq!(open.shortcut, "^O");
}

#[cfg(test)]
#[test]
fn exercise_menu_and_other_menu_sets_load() {
    let exercises = exercises().unwrap();
    assert_eq!(exercises.title, "Övn");
    assert!(
        exercises
            .entries
            .iter()
            .any(|entry| entry.submenu && entry.label == "Grunder CAD del 1")
    );
    // Every menu set the Menyer menu offers is embedded and has menus.
    for entry in load()
        .iter()
        .find(|menu| menu.title == "Menyer")
        .unwrap()
        .entries
        .iter()
    {
        if let Some(file) = entry.command.strip_prefix("ELMENU;") {
            let file = file.trim_end_matches(';');
            let bytes = crate::symbol_library::find_menu(file).unwrap_or_else(|| panic!("{file}"));
            assert!(!load_from(&decode(bytes)).is_empty(), "{file}");
        }
    }
}
