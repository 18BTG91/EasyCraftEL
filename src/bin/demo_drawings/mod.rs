/// EasyEL's example drawings: (title, file in the EasyEL folder).
const FILES: [(&str, &str); 6] = [
    ("Installationsel", "Installation.fcw"),
    ("Kretsschema", "Kretsschema.fcw"),
    ("Enlinjeschema", "Enlinje.fcw"),
    ("Planritning", "Planritning.fcw"),
    ("Larm", "Larm.fcw"),
    ("Utrymningsplan", "Utrymning.fcw"),
];

/// The examples, built in or read from the installed EasyEL.
pub fn drawings() -> &'static [(&'static str, &'static [u8])] {
    #[cfg(feature = "inbyggd-easyel")]
    {
        let _ = FILES;
        &DRAWINGS
    }
    #[cfg(not(feature = "inbyggd-easyel"))]
    {
        static FOUND: std::sync::OnceLock<Vec<(&'static str, &'static [u8])>> = std::sync::OnceLock::new();
        FOUND.get_or_init(|| {
            FILES
                .iter()
                .filter_map(|&(title, file)| Some((title, crate::easyel_files::file(file)?)))
                .collect()
        })
    }
}

#[cfg(feature = "inbyggd-easyel")]
pub const DRAWINGS: [(&str, &[u8]); 6] = [
    ("Installationsel", include_bytes!("Installation.fcw")),
    ("Kretsschema", include_bytes!("Kretsschema.fcw")),
    ("Enlinjeschema", include_bytes!("Enlinje.fcw")),
    ("Planritning", include_bytes!("Planritning.fcw")),
    ("Larm", include_bytes!("Larm.fcw")),
    ("Utrymningsplan", include_bytes!("Utrymning.fcw")),
];

#[cfg(all(test, feature = "inbyggd-easyel"))]
#[test]
fn original_examples_open_without_installation() {
    for (title, bytes) in DRAWINGS {
        let (marks, skipped) =
            super::fcw_import::import(bytes).unwrap_or_else(|error| panic!("{title}: {error}"));
        assert!(!marks.is_empty());
        println!(
            "{title}: {} objects, {skipped} skipped records",
            marks.len()
        );
    }
}

#[cfg(all(test, feature = "inbyggd-easyel"))]
#[test]
fn original_examples_keep_their_background() {
    // EasyEL shows its installation drawings on white and its diagrams on black.
    for (title, bytes) in DRAWINGS {
        let payload = crate::fcw::decode_payload(bytes).unwrap();
        let white = !matches!(title, "Kretsschema" | "Enlinjeschema");
        assert_eq!(crate::fcw::white_background(&payload), Some(white), "{title}");
        let mut studio = crate::Studio::default();
        studio.settings.white_background = !white;
        studio.open_original_example(title, bytes);
        assert_eq!(studio.settings.white_background, white, "{title}");
    }
}

#[cfg(all(test, feature = "inbyggd-easyel"))]
#[test]
fn installation_field_table_is_read() {
    // EasyEL's field table: symbol types with their next designation, and the
    // title block fields.
    let payload = crate::fcw::decode_payload(DRAWINGS[0].1).unwrap();
    let records = crate::fcw::info_records(&payload);
    assert_eq!(records.len(), 4);
    let fields: Vec<(String, String)> = records.iter().flat_map(|record| crate::fcw::info_fields(record)).collect();
    for (name, value) in [("Säkerhetsbrytare", ""), ("Benämning", "FO0"), ("Ampere", "10A"), ("Projektnummer", ""), ("Granskad", "")] {
        assert!(fields.iter().any(|(n, v)| n == name && v == value), "{name} = {value} in {fields:?}");
    }
}
