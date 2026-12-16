//! Benämningar i kretsschema (K1, F2, X3 …): which letter a symbol gets, the next
//! free number, and the texts EasyEL writes for cross references and part numbers.
use serde::{Deserialize, Serialize};

/// Textregler: how a symbol with this letter gets its name.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
pub struct TextRule {
    pub prefix: String,
    pub mode: Mode,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Debug)]
pub enum Mode {
    /// Tilldela automatiskt.
    Automatic,
    /// Fråga (förslag).
    AskWithProposal,
    /// Fråga (utan förslag).
    Ask,
    /// Ingen benämning.
    None,
}

impl Mode {
    pub const ALL: [Mode; 4] = [Mode::Automatic, Mode::AskWithProposal, Mode::Ask, Mode::None];

    pub fn label(self) -> &'static str {
        match self {
            Mode::Automatic => "Tilldela automatiskt",
            Mode::AskWithProposal => "Fråga (förslag)",
            Mode::Ask => "Fråga (utan förslag)",
            Mode::None => "Ingen benämning",
        }
    }
}

/// The letters EasyEL's schematic symbols are named with, and what they are.
pub const PREFIXES: [(&str, &str); 10] = [
    ("K", "Reläer och kontaktorer"),
    ("F", "Säkringar och skydd"),
    ("Q", "Grupper (1-fas, 3-fas)"),
    ("S", "Manöverdon"),
    ("B", "Givare"),
    ("A", "PLC, KNX och allmänna apparater"),
    ("M", "Motorer"),
    ("H", "Lampor och signaler"),
    ("E", "Övriga yttre apparater"),
    ("X", "Plintar"),
];

pub fn default_rules() -> Vec<TextRule> {
    PREFIXES
        .iter()
        .map(|(prefix, _)| TextRule { prefix: (*prefix).into(), mode: Mode::AskWithProposal })
        .collect()
}

/// The letter for a symbol file of the schematic libraries, e.g.
/// `#Symbol\Vertikal\Rela\Kontaktor` → `K`; `None` for symbols without a name.
pub fn prefix_for(file: &str) -> Option<&'static str> {
    let path = file.trim_start_matches('#').replace('\\', "/").to_lowercase();
    let mut parts = path.split('/').skip_while(|part| *part == "symbol");
    let family = parts.next()?;
    if !["vertikal", "horison", "horisont", "enlinje"].contains(&family) {
        return None;
    }
    let folder = parts.next()?;
    let stem = parts.last().unwrap_or_default();
    Some(match folder {
        "rela" => "K",
        "sakringar" => "F",
        "1fas" | "3fas" => "Q",
        "hand" => "S",
        "givare" => "B",
        "plcin" | "plcut" | "plckombi" | "knx" => "A",
        "misc" if stem.starts_with("plint") => "X",
        "yttre" if stem.contains("motor") => "M",
        "yttre" if stem.contains("lamp") || stem.contains("sign") => "H",
        "yttre" => "E",
        _ => return None,
    })
}

/// `K12`, `-K12` or `=A1-K12` → (`K`, 12).
pub fn split(text: &str) -> Option<(&str, u32)> {
    let name = text.trim().rsplit('-').next()?.trim_start_matches(['=', '+']);
    let digits = name.find(|c: char| c.is_ascii_digit())?;
    let (prefix, number) = name.split_at(digits);
    if prefix.is_empty() || !prefix.chars().all(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    Some((prefix, number.parse().ok()?))
}

/// The next number after the highest one already used with `prefix`.
pub fn next_free<'a>(names: impl Iterator<Item = &'a str>, prefix: &str) -> u32 {
    names
        .filter_map(split)
        .filter(|(used, _)| used.eq_ignore_ascii_case(prefix))
        .map(|(_, number)| number)
        .max()
        .unwrap_or(0)
        + 1
}

/// A name as EasyEL writes it: `-K1` with IEC dashes, else `K1`.
pub fn format(prefix: &str, number: u32, dash: bool) -> String {
    if dash { format!("-{prefix}{number}") } else { format!("{prefix}{number}") }
}

/// Korsreferenser are written as `/2,/5`: the other sheets the name is used on.
pub fn is_reference(text: &str) -> bool {
    text.starts_with('/')
}

#[cfg(test)]
pub fn reference(sheets: &[String]) -> String {
    sheets.iter().map(|sheet| format!("/{sheet}")).collect::<Vec<_>>().join(",")
}

/// Partnummer are written in brackets: `(12)`.
pub fn part_number(text: &str) -> Option<u32> {
    text.strip_prefix('(')?.strip_suffix(')')?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_letters_and_numbers() {
        assert_eq!(prefix_for("#Symbol\\Vertikal\\Rela\\Kontaktor"), Some("K"));
        assert_eq!(prefix_for("#SYMBOL\\HORISON\\SAKRINGAR\\x"), Some("F"));
        assert_eq!(prefix_for("#Symbol\\Vertikal\\Sakringar\\Dsakr"), Some("F"));
        assert_eq!(prefix_for("#Symbol\\Vertikal\\Misc\\plint"), Some("X"));
        assert_eq!(prefix_for("#Symbol\\Vertikal\\Misc\\Forb"), None);
        assert_eq!(prefix_for("#Symbol\\Byggel\\Uttag\\UttagN"), None);
        assert_eq!(split("-K12"), Some(("K", 12)));
        assert_eq!(split("=A1-KA3"), Some(("KA", 3)));
        assert_eq!(split("Motor"), None);
        assert_eq!(next_free(["K1", "-K7", "F9", "/3"].into_iter(), "K"), 8);
        assert_eq!(next_free(std::iter::empty(), "X"), 1);
        assert_eq!(format("K", 3, true), "-K3");
        assert_eq!(reference(&["2".into(), "5".into()]), "/2,/5");
        assert_eq!(part_number("(12)"), Some(12));
        assert_eq!(part_number("12"), None);
    }
}
