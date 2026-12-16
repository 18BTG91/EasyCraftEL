use std::{
    env, fs,
    io::{self, Write},
    path::Path,
};

fn pack(root: &Path, directory: &Path, extensions: &[&str], output: &mut impl Write) -> io::Result<()> {
    let mut entries = fs::read_dir(directory)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            pack(root, &path, extensions, output)?;
        } else if kind.is_file()
            && path
                .extension()
                .is_some_and(|ext| extensions.iter().any(|wanted| ext.eq_ignore_ascii_case(wanted)))
        {
            let name = path
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            let bytes = fs::read(&path)?;
            output.write_all(&u32::try_from(name.len()).unwrap().to_le_bytes())?;
            output.write_all(&u32::try_from(bytes.len()).unwrap().to_le_bytes())?;
            output.write_all(name.as_bytes())?;
            output.write_all(&bytes)?;
        }
    }
    Ok(())
}

fn pack_folder(folder: &str, file: &str, extensions: &[&str]) -> io::Result<()> {
    let root = Path::new(folder);
    println!("cargo:rerun-if-changed={}", root.display());
    let output = Path::new(&env::var_os("OUT_DIR").unwrap()).join(file);
    let mut output = io::BufWriter::new(fs::File::create(output)?);
    pack(root, root, extensions, &mut output)?;
    output.flush()
}

fn main() -> io::Result<()> {
    // Without EasyEL's files built in nothing is packed (and the folders need not exist).
    if env::var_os("CARGO_FEATURE_INBYGGD_EASYEL").is_none() {
        return Ok(());
    }
    pack_folder("assets/symbols", "symbol-library.bin", &["fcw"])?;
    pack_folder("assets/ikoner", "icon-menus.bin", &["fcw"])?;
    pack_folder("assets/menyer", "menus.bin", &["mnu"])?;
    // Drawing frames (`Ritramar`): templates, title blocks, their descriptions and layer files.
    pack_folder("assets/ritramar", "frames.bin", &["fct", "fcw", "txt", "lyr"])?;
    // Right-click menus of the toolbar buttons (`CMENU;#ikoner\cmenu\trim.cmn;`).
    pack_folder("assets/ikoner", "context-menus.bin", &["cmn"])
}
