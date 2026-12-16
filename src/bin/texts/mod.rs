//! Text commands (Räkna upp, Sök, Sök och ersätt) and symbol counting
//! (Räkna, Räkna allt, Materiallista).

use std::collections::BTreeMap;

/// Räkna upp (TINC): adds `step` to the last number in `text`, keeping its
/// leading zeros; text without a number gets one appended.
pub fn increment(text: &str, step: i64) -> String {
    let bytes = text.as_bytes();
    let Some(end) = bytes.iter().rposition(u8::is_ascii_digit).map(|at| at + 1) else {
        return format!("{text}{}", step.max(1));
    };
    let start = bytes[..end]
        .iter()
        .rposition(|byte| !byte.is_ascii_digit())
        .map_or(0, |at| at + 1);
    let digits = &text[start..end];
    let value = digits
        .parse::<i64>()
        .unwrap_or(0)
        .saturating_add(step)
        .max(0);
    format!(
        "{}{:0width$}{}",
        &text[..start],
        value,
        &text[end..],
        width = digits.len()
    )
}

/// The name question's arrow keys: `step` added to the first number in `text`
/// (`-K1:13` → `-K2:13`); text without a number gets one.
pub fn increment_first(text: &str, step: i64) -> String {
    let bytes = text.as_bytes();
    let Some(start) = bytes.iter().position(u8::is_ascii_digit) else {
        return format!("{text}{}", step.max(1));
    };
    let end = bytes[start..].iter().position(|byte| !byte.is_ascii_digit()).map_or(text.len(), |at| start + at);
    let digits = &text[start..end];
    let value = digits.parse::<i64>().unwrap_or(0).saturating_add(step).max(0);
    // Leading zeros (`X01`) are kept; K10 counts down to K9.
    let width = if digits.len() > 1 && digits.starts_with('0') { digits.len() } else { 1 };
    format!("{}{:0width$}{}", &text[..start], value, &text[end..])
}

/// Räkna upp värden: what is done to the chosen group of digits.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CountAction {
    /// Räkna upp: add the value (subtract when inverted with Ctrl).
    Increment,
    /// Byt ut: the digits become the value.
    Replace,
    /// Prefix and Suffix: the value is added before or after (removed when inverted).
    Prefix,
    Suffix,
}

impl CountAction {
    pub const ALL: [(Self, &'static str); 4] =
        [(Self::Increment, "Räkna upp"), (Self::Replace, "Byt ut"), (Self::Prefix, "Prefix"), (Self::Suffix, "Suffix")];
}

/// The byte range of digit group `group` (0 = the first) in `text`.
fn digit_group(text: &str, group: usize) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut at = 0;
    let mut found = 0;
    while at < bytes.len() {
        if bytes[at].is_ascii_digit() {
            let start = at;
            while at < bytes.len() && bytes[at].is_ascii_digit() {
                at += 1;
            }
            if found == group {
                return Some((start, at));
            }
            found += 1;
        } else {
            at += 1;
        }
    }
    None
}

/// Räkna upp värden on one text: None when nothing changes (no such digit group,
/// or a prefix to remove that is not there).
pub fn change_group(text: &str, action: CountAction, value: &str, group: usize, invert: bool) -> Option<String> {
    let changed = match action {
        CountAction::Increment => {
            let (start, end) = digit_group(text, group)?;
            let step = value.trim().parse::<i64>().unwrap_or(1);
            let step = if invert { -step } else { step };
            let digits = &text[start..end];
            let number = digits.parse::<i64>().unwrap_or(0).saturating_add(step).max(0);
            let width = if digits.len() > 1 && digits.starts_with('0') { digits.len() } else { 1 };
            format!("{}{:0width$}{}", &text[..start], number, &text[end..])
        }
        CountAction::Replace => {
            let (start, end) = digit_group(text, group)?;
            format!("{}{}{}", &text[..start], value.trim(), &text[end..])
        }
        CountAction::Prefix if invert => text.strip_prefix(value)?.to_string(),
        CountAction::Suffix if invert => text.strip_suffix(value)?.to_string(),
        CountAction::Prefix => format!("{value}{text}"),
        CountAction::Suffix => format!("{text}{value}"),
    };
    (changed != text).then_some(changed)
}

/// Sökvillkor: `*` for any characters and `?` for one, case-insensitive. An empty
/// condition matches every text.
pub fn matches_pattern(text: &str, pattern: &str) -> bool {
    let pattern = pattern.trim();
    if pattern.is_empty() {
        return true;
    }
    let text: Vec<char> = text.trim().to_lowercase().chars().collect();
    let pattern: Vec<char> = pattern.to_lowercase().chars().collect();
    // Classic wildcard matching with backtracking on the last star.
    let (mut t, mut p, mut star, mut mark) = (0, 0, None, 0);
    while t < text.len() {
        if p < pattern.len() && (pattern[p] == '?' || pattern[p] == text[t]) {
            t += 1;
            p += 1;
        } else if p < pattern.len() && pattern[p] == '*' {
            star = Some(p);
            mark = t;
            p += 1;
        } else if let Some(at) = star {
            p = at + 1;
            mark += 1;
            t = mark;
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|c| *c == '*')
}

/// Ersätt text: how `find` has to match.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Match {
    Whole,
    Part,
    Start,
}

/// Ersätt text with Matcha (hela, del av, början) and Strunta i stora/små.
pub fn replace_matching(text: &str, find: &str, with: &str, mode: Match, ignore_case: bool) -> Option<String> {
    if find.is_empty() {
        return None;
    }
    let same = |a: &str, b: &str| if ignore_case { a.to_lowercase() == b.to_lowercase() } else { a == b };
    match mode {
        Match::Whole => same(text.trim(), find).then(|| with.to_string()),
        Match::Start => {
            let head = text.get(..find.len())?;
            same(head, find).then(|| format!("{with}{}", &text[find.len()..]))
        }
        Match::Part if ignore_case => replace(text, find, with),
        Match::Part => text.contains(find).then(|| text.replace(find, with)).filter(|new| new != text),
    }
}

/// Case-insensitive search used by Sök.
pub fn contains(haystack: &str, needle: &str) -> bool {
    !needle.is_empty() && haystack.to_lowercase().contains(&needle.to_lowercase())
}

/// Sök och ersätt: replaces every case-insensitive match; returns the new
/// text when something changed.
pub fn replace(text: &str, find: &str, with: &str) -> Option<String> {
    if !contains(text, find) {
        return None;
    }
    let lower = text.to_lowercase();
    let needle = find.to_lowercase();
    let mut result = String::new();
    let mut rest = 0;
    // Lowercasing can change byte lengths outside ASCII; only trust matches that
    // line up with the original text.
    for (at, _) in lower.match_indices(&needle) {
        if at < rest || !text.is_char_boundary(at) || !text.is_char_boundary(at + needle.len()) {
            continue;
        }
        result.push_str(&text[rest..at]);
        result.push_str(with);
        rest = at + needle.len();
    }
    result.push_str(&text[rest..]);
    (result != text).then_some(result)
}

/// Counts names, sorted alphabetically.
pub fn count<'a>(names: impl IntoIterator<Item = &'a str>) -> Vec<(String, usize)> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for name in names {
        *counts.entry(name.to_string()).or_default() += 1;
    }
    counts.into_iter().collect()
}

/// Materiallista as CSV for a spreadsheet (semicolon separated, as Swedish Excel wants).
pub fn material_csv(rows: &[(String, usize)]) -> String {
    let mut csv = String::from("Benämning;Antal\r\n");
    for (name, count) in rows {
        csv.push_str(&format!("{};{count}\r\n", name.replace(';', ",")));
    }
    csv
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_up_values_by_digit_group() {
        use CountAction::*;
        assert_eq!(change_group("-K1:13", Increment, "1", 0, false).as_deref(), Some("-K2:13"));
        assert_eq!(change_group("-K1:13", Increment, "1", 1, false).as_deref(), Some("-K1:14"));
        assert_eq!(change_group("-K1:13", Increment, "1", 2, false), None, "no third group");
        assert_eq!(change_group("X09", Increment, "2", 0, false).as_deref(), Some("X11"));
        assert_eq!(change_group("F12", Increment, "1", 0, true).as_deref(), Some("F11"), "Ctrl counts down");
        assert_eq!(change_group("F12", Replace, "7", 0, false).as_deref(), Some("F7"));
        assert_eq!(change_group("12", Prefix, "-X", 0, false).as_deref(), Some("-X12"));
        assert_eq!(change_group("-X12", Prefix, "-X", 0, true).as_deref(), Some("12"));
        assert_eq!(change_group("K1", Suffix, "A", 0, false).as_deref(), Some("K1A"));
        assert!(matches_pattern("K12", "k*"));
        assert!(matches_pattern("K12", "?1?"));
        assert!(!matches_pattern("F12", "K*"));
        assert!(matches_pattern("anything", ""));
        assert_eq!(replace_matching("K1", "k1", "K9", Match::Whole, true).as_deref(), Some("K9"));
        assert_eq!(replace_matching("K12", "K1", "K9", Match::Whole, true), None);
        assert_eq!(replace_matching("K12", "K1", "Q", Match::Start, false).as_deref(), Some("Q2"));
        assert_eq!(replace_matching("aK1", "k1", "Q", Match::Part, false), None, "case counts");
        assert_eq!(replace_matching("aK1", "k1", "Q", Match::Part, true).as_deref(), Some("aQ"));
    }

    #[test]
    fn counting_up_keeps_zeros_and_suffix() {
        assert_eq!(increment("K1", 1), "K2");
        assert_eq!(increment("Grupp 09a", 1), "Grupp 10a");
        assert_eq!(increment("A-007", 1), "A-008");
        assert_eq!(increment("Kök", 1), "Kök1");
        assert_eq!(increment("L3", -1), "L2");
    }

    #[test]
    fn search_and_replace_ignore_case() {
        assert!(contains("Uttag Kök", "kök"));
        assert_eq!(
            replace("Kök och KÖK", "kök", "Hall").as_deref(),
            Some("Hall och Hall")
        );
        assert_eq!(replace("Sovrum", "kök", "Hall"), None);
    }

    #[test]
    fn material_list_counts_each_name() {
        let rows = count(["Uttag", "Dosa", "Uttag"]);
        assert_eq!(rows, [("Dosa".to_string(), 1), ("Uttag".to_string(), 2)]);
        assert_eq!(
            material_csv(&rows),
            "Benämning;Antal\r\nDosa;1\r\nUttag;2\r\n"
        );
    }
}
