//! EasyEL's own files (menus, symbols, frames, icons, example drawings).
//!
//! The normal build has them built in (the `inbyggd-easyel` feature). The build
//! for handing out has none of them: it reads them from an EasyEL installed on
//! the same computer, such as the free EasyEL Demo, so PK Data's files are never
//! passed on with EasyCraftEL.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

/// Whether this build carries EasyEL's files itself.
pub const BUILT_IN: bool = cfg!(feature = "inbyggd-easyel");

/// Where a folder picked by hand is remembered between runs.
fn setting() -> Option<PathBuf> {
    let base = std::env::var_os("APPDATA")?;
    Some(Path::new(&base).join("EasyCraftEL").join("easyel-mapp.txt"))
}

/// An EasyEL folder has the program's main menu file in it.
pub fn is_easyel(folder: &Path) -> bool {
    child(folder, "Ecw32.mnu").is_some_and(|path| path.is_file())
}

/// Folders worth trying, the most likely first.
fn candidates() -> Vec<PathBuf> {
    let mut found = Vec::new();
    if let Some(text) = setting().and_then(|path| std::fs::read_to_string(path).ok()) {
        found.push(PathBuf::from(text.trim()));
    }
    let mut bases: Vec<PathBuf> = ["ProgramFiles(x86)", "ProgramFiles", "ProgramW6432"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .collect();
    if let Some(drive) = std::env::var_os("SystemDrive") {
        bases.push(PathBuf::from(drive).join("\\"));
    }
    for base in bases {
        let Ok(entries) = std::fs::read_dir(&base) else { continue };
        let mut named: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .filter(|entry| {
                let name = entry.file_name().to_string_lossy().to_lowercase();
                name.starts_with("easyel") || name.starts_with("fastel") || name.starts_with("pk data")
            })
            .map(|entry| entry.path())
            .collect();
        // The full program before its demo.
        named.sort_by_key(|path| path.to_string_lossy().to_lowercase().contains("demo"));
        for folder in named {
            found.push(folder.clone());
            if let Ok(inner) = std::fs::read_dir(&folder) {
                found.extend(inner.filter_map(Result::ok).map(|entry| entry.path()).filter(|path| path.is_dir()));
            }
        }
    }
    found
}

/// The EasyEL folder this run reads from, if there is one.
pub fn folder() -> Option<&'static Path> {
    static FOLDER: OnceLock<Option<PathBuf>> = OnceLock::new();
    FOLDER
        .get_or_init(|| {
            // A folder named in EASYCRAFTEL_EASYEL is the only one tried.
            if let Some(named) = std::env::var_os("EASYCRAFTEL_EASYEL") {
                return Some(PathBuf::from(named)).filter(|folder| is_easyel(folder));
            }
            candidates().into_iter().find(|folder| is_easyel(folder))
        })
        .as_deref()
}

/// Remembers a folder picked by hand, for the next start.
pub fn remember(folder: &Path) -> std::io::Result<()> {
    let path = setting().ok_or_else(|| std::io::Error::other("APPDATA saknas"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, folder.display().to_string())
}

/// `relative` below `root`, each part matched without regard to case as Windows does.
fn child(root: &Path, relative: &str) -> Option<PathBuf> {
    let mut at = root.to_path_buf();
    for part in relative.split(['/', '\\']).filter(|part| !part.is_empty()) {
        let exact = at.join(part);
        at = if exact.exists() {
            exact
        } else {
            std::fs::read_dir(&at)
                .ok()?
                .filter_map(Result::ok)
                .find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(part))?
                .path()
        };
    }
    Some(at)
}

fn cache() -> &'static Mutex<HashMap<String, Option<&'static [u8]>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Option<&'static [u8]>>>> = OnceLock::new();
    CACHE.get_or_init(Mutex::default)
}

/// Read once and kept for the rest of the run.
fn kept(key: String, read: impl FnOnce() -> Option<Vec<u8>>) -> Option<&'static [u8]> {
    let mut cache = cache().lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    *cache.entry(key).or_insert_with(|| read().map(|bytes| &*Box::leak(bytes.into_boxed_slice())))
}

/// A file in the EasyEL folder (`Ritramar/IWizard/Lager/Standard.lyr`).
pub fn file(relative: &str) -> Option<&'static [u8]> {
    let root = folder()?;
    kept(format!("file:{relative}"), || std::fs::read(child(root, relative)?).ok())
}

/// The files with one of `extensions` below `folder_name` in the EasyEL folder,
/// in the pack format build.rs writes (u32 name length, u32 size, name, bytes),
/// names relative to `folder_name` with `/`. `extra` adds files from elsewhere in
/// the EasyEL folder to the top level: (name in the pack, path in EasyEL).
pub fn pack(folder_name: &str, extensions: &[&str], extra: &[(&str, &str)]) -> &'static [u8] {
    let Some(root) = folder() else { return &[] };
    let key = format!("pack:{folder_name}:{extensions:?}:{extra:?}");
    kept(key, || Some(pack_folder(root, folder_name, extensions, extra)))
        .unwrap_or(&[])
}

fn pack_folder(root: &Path, folder_name: &str, extensions: &[&str], extra: &[(&str, &str)]) -> Vec<u8> {
    let mut output = Vec::new();
    if let Some(base) = child(root, folder_name) {
        let extra: Vec<(String, PathBuf)> = extra
            .iter()
            .filter_map(|(name, path)| Some((name.to_string(), child(root, path)?)))
            .collect();
        pack_into(&base, &base, extensions, &extra, &mut output);
    }
    output
}

fn pack_into(root: &Path, directory: &Path, extensions: &[&str], extra: &[(String, PathBuf)], output: &mut Vec<u8>) {
    let Ok(entries) = std::fs::read_dir(directory) else { return };
    // (name to sort by, path on disk, name in the pack when it is an added file)
    let mut items: Vec<(std::ffi::OsString, PathBuf, Option<String>)> =
        entries.filter_map(Result::ok).map(|entry| (entry.file_name(), entry.path(), None)).collect();
    items.extend(extra.iter().map(|(name, path)| (name.into(), path.clone(), Some(name.clone()))));
    items.sort_by(|a, b| a.0.cmp(&b.0));
    for (_, path, added) in items {
        if path.is_dir() {
            pack_into(root, &path, extensions, &[], output);
            continue;
        }
        let wanted = path
            .extension()
            .is_some_and(|ext| extensions.iter().any(|wanted| ext.eq_ignore_ascii_case(wanted)));
        if !path.is_file() || !wanted {
            continue;
        }
        let name = added.unwrap_or_else(|| {
            path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/")
        });
        let Ok(bytes) = std::fs::read(&path) else { continue };
        let (Ok(name_length), Ok(size)) = (u32::try_from(name.len()), u32::try_from(bytes.len())) else { continue };
        output.extend_from_slice(&name_length.to_le_bytes());
        output.extend_from_slice(&size.to_le_bytes());
        output.extend_from_slice(name.as_bytes());
        output.extend_from_slice(&bytes);
    }
}

#[cfg(all(test, feature = "inbyggd-easyel"))]
mod tests {
    use super::*;

    /// The EasyEL Demo copy next to the project, when it is there.
    fn demo() -> Option<PathBuf> {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("EasyEL Demo");
        is_easyel(&folder).then_some(folder)
    }

    #[test]
    fn packs_read_from_easyel_match_the_built_in_ones() {
        let Some(root) = demo() else { return };
        let same = |ours: Vec<u8>, built: &[u8], what: &str| {
            assert_eq!(ours.len(), built.len(), "{what}");
            assert!(ours == built, "{what}");
        };
        use crate::symbol_library as library;
        same(pack_folder(&root, "Symbol", &["fcw"], &[]), library::built_in_symbols(), "Symbol");
        same(pack_folder(&root, "ikoner", &["fcw"], &[]), library::built_in_icon_menus(), "ikoner");
        same(pack_folder(&root, "ikoner", &["cmn"], &[]), library::built_in_context_menus(), "cmenu");
        same(pack_folder(&root, "Ritramar", &["fct", "fcw", "txt", "lyr"], &[]), library::built_in_frames(), "Ritramar");
        same(
            pack_folder(&root, "Menyer", &["mnu"], &[("ovningar.mnu", "Symbol/Ovning/ovningar.mnu")]),
            library::built_in_menus(),
            "Menyer",
        );
    }

    #[test]
    fn paths_are_found_whatever_their_case() {
        let Some(root) = demo() else { return };
        assert!(child(&root, "menyer/INSTA.MNU").is_some_and(|path| path.is_file()));
        assert!(child(&root, "ritramar/iwizard/lager/standard.lyr").is_some_and(|path| path.is_file()));
        assert!(child(&root, "Saknas/Inte.fcw").is_none());
    }
}
