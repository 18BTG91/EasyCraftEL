//! EasyEL sheets ("blad"): each floor ("våning") has a set of named sheets, and a
//! layer file (`Ritramar\IWizard\Lager\Standard.lyr`) says on which sheets each
//! symbol layer belongs: `  50, Belysning,	Uttag` puts outlets on Belysning.

pub struct LayerTable {
    /// Sheet names in file order.
    pub sheets: Vec<String>,
    layers: Vec<(u16, String)>,
}

impl LayerTable {
    /// Reads a `.lyr` file (Windows-1252 text, `layer, sheet, description`).
    pub fn parse(bytes: &[u8]) -> Self {
        let text: String = bytes.iter().map(|&byte| char::from(byte)).collect();
        let mut sheets: Vec<String> = Vec::new();
        let mut layers = Vec::new();
        for line in text.lines() {
            let mut fields = line.split(',').map(str::trim);
            let (Some(layer), Some(sheet)) = (fields.next(), fields.next()) else {
                continue;
            };
            let (Ok(layer), false) = (layer.parse::<u16>(), sheet.is_empty()) else {
                continue;
            };
            if !sheets.iter().any(|known| known == sheet) {
                sheets.push(sheet.to_string());
            }
            layers.push((layer, sheet.to_string()));
        }
        Self { sheets, layers }
    }

    pub fn standard() -> Self {
        #[cfg(feature = "inbyggd-easyel")]
        let bytes: &[u8] = include_bytes!("../../../assets/lager/Standard.lyr");
        #[cfg(not(feature = "inbyggd-easyel"))]
        let bytes = crate::easyel_files::file("Ritramar/IWizard/Lager/Standard.lyr").unwrap_or_default();
        Self::parse(bytes)
    }

    /// The sheets a symbol on `layer` belongs on, in file order.
    pub fn sheets_for_layer(&self, layer: u16) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        for (candidate, sheet) in &self.layers {
            if *candidate == layer && !found.contains(&sheet.as_str()) {
                found.push(sheet);
            }
        }
        found
    }
}

/// `01 Belysning`: floor number and sheet name, as EasyEL titles a sheet.
pub fn label(floor: u32, sheet: &str) -> String {
    format!("{floor:02} {sheet}")
}

/// Splits a sheet label back into floor and name; a bare name is on floor 1.
pub fn split(label: &str) -> (u32, &str) {
    match label.split_once(' ') {
        Some((floor, name)) if floor.len() >= 2 && floor.chars().all(|c| c.is_ascii_digit()) => {
            (floor.parse().unwrap_or(1), name)
        }
        _ => (1, label),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standard_layers_put_outlets_on_lighting_and_power() {
        let table = LayerTable::standard();
        assert_eq!(
            table.sheets,
            [
                "Område",
                "Stomme",
                "Kanalisation",
                "Centraler",
                "Belysning",
                "Kraft",
                "Tele",
                "Inredning"
            ]
        );
        assert_eq!(table.sheets_for_layer(50), ["Belysning", "Kraft"]);
        assert_eq!(table.sheets_for_layer(200), ["Inredning"]);
        assert!(table.sheets_for_layer(9999).is_empty());
    }

    #[test]
    fn labels_round_trip() {
        assert_eq!(label(1, "Belysning"), "01 Belysning");
        assert_eq!(split("02 Kraft"), (2, "Kraft"));
        assert_eq!(split("Kraft"), (1, "Kraft"));
    }
}
