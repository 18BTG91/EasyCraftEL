use std::{
    collections::BTreeMap,
    fs,
    io::{self, Read},
    path::Path,
};
mod fcw;

fn version(header: &[u8]) -> Option<&str> {
    let tail = header.strip_prefix(b"FCW (FastCAD for Windows) ")?;
    let end = tail.iter().position(|byte| *byte == b'\r')?;
    let value = std::str::from_utf8(&tail[..end]).ok()?;
    (!value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || byte == b'.'))
    .then_some(value)
}

fn inspect(path: &Path) -> io::Result<()> {
    let mut header = Vec::new();
    fs::File::open(path)?.take(128).read_to_end(&mut header)?;
    match version(&header) {
        Some(version) => println!("{}\tFastCAD {version}", path.display()),
        None => println!("{}\tokänd FCW-header", path.display()),
    }
    let bytes = fs::read(path)?;
    let payload = fcw::decode_payload(&bytes)?;
    println!(
        "  {} decompressed bytes, prefix {:02x?}",
        payload.len(),
        &payload[..payload.len().min(16)]
    );
    Ok(())
}

fn main() -> io::Result<()> {
    let mut paths = std::env::args_os().skip(1);
    if let Some(first) = paths.next() {
        if first == "--write-fixture" {
            use std::io::Write;
            let template = paths
                .next()
                .ok_or_else(|| io::Error::other("Missing empty FCW template"))?;
            let destination = paths
                .next()
                .ok_or_else(|| io::Error::other("Missing output path"))?;
            let lines = [
                [10., 10., 90., 10.],
                [90., 10., 50., 70.],
                [50., 70., 10., 10.],
            ];
            let file = fcw::write_line_fixture(&fs::read(template)?, &lines)?;
            let payload = fcw::decode_payload(&file)?;
            let decoded: Vec<_> = fcw::records_at(&payload, fcw::entity_start(&payload).unwrap())
                .filter_map(|(_, tag, record)| fcw::line_coordinates(tag, record))
                .collect();
            if decoded != lines {
                return Err(io::Error::other("Unexpected fixture round-trip"));
            }
            fs::File::create_new(destination)?.write_all(&file)?;
            println!("Wrote and re-read all {} fixture lines.", decoded.len());
            return Ok(());
        }
        if first == "--sections" {
            let file = paths
                .next()
                .ok_or_else(|| io::Error::other("Missing FCW file"))?;
            let payload = fcw::decode_payload(&fs::read(file)?)?;
            for (offset, tag, record) in fcw::records_at(&payload, 0x100) {
                println!("{offset:06x}  tag {tag:#06x}  length {}", record.len());
            }
            for group in fcw::entity_groups(&payload).take(12) {
                if let Some(name) = fcw::group_name(&payload, &group) {
                    println!("Symbol name: {name}");
                }
                println!(
                    "Entities {:#x}..{:#x}, separator {:?}",
                    group.start, group.end, group.separator
                );
                for (offset, tag, record) in
                    fcw::records_at(&payload[..group.end], group.start).take(16)
                {
                    println!(
                        "{offset:06x}  entity tag {tag:#010x}  length {}",
                        record.len()
                    );
                    if let Some([x1, y1, x2, y2]) = fcw::line_coordinates(tag, record) {
                        println!("        ({x1:.3}, {y1:.3}) → ({x2:.3}, {y2:.3})");
                    }
                    if let Some(edges) = fcw::path_coordinates(tag, record) {
                        println!("        path: {} edges", edges.len());
                    }
                    if let Some((reference, position)) = fcw::translated_insert(tag, record) {
                        println!("        insert reference {reference:#04x} at {position:?}");
                    }
                }
            }
            return Ok(());
        }
        if first == "--payload" {
            let file = paths
                .next()
                .ok_or_else(|| io::Error::other("Missing FCW file"))?;
            let destination = paths
                .next()
                .ok_or_else(|| io::Error::other("Missing output path"))?;
            fs::write(destination, fcw::decode_payload(&fs::read(file)?)?)?;
            return Ok(());
        }
        if first == "--slice" {
            let file = paths
                .next()
                .ok_or_else(|| io::Error::other("Missing FCW file"))?;
            let offset = paths
                .next()
                .and_then(|value| {
                    let value = value.to_str()?;
                    usize::from_str_radix(value.trim_start_matches("0x"), 16).ok()
                })
                .ok_or_else(|| io::Error::other("Missing hexadecimal offset"))?;
            let payload = fcw::decode_payload(&fs::read(file)?)?;
            let window = payload
                .get(offset..)
                .ok_or_else(|| io::Error::other("Offset outside payload"))?;
            for (row, chunk) in window[..window.len().min(384)].chunks(16).enumerate() {
                let hex = chunk
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                let ascii: String = chunk
                    .iter()
                    .map(|&byte| {
                        if byte.is_ascii_graphic() {
                            char::from(byte)
                        } else {
                            '.'
                        }
                    })
                    .collect();
                println!("{:06x}  {hex:47}  {ascii}", offset + row * 16);
            }
            return Ok(());
        }
        if first == "--inventory" {
            let root = paths
                .next()
                .ok_or_else(|| io::Error::other("Missing inventory root"))?;
            let mut counts = BTreeMap::new();
            inventory(Path::new(&root), &mut counts)?;
            for ((version, stream, result), count) in counts {
                println!("{count}\t{version}\t{stream}\t{result}");
            }
            return Ok(());
        }
        inspect(Path::new(&first))?;
    }
    for path in paths {
        inspect(Path::new(&path))?;
    }
    Ok(())
}

fn inventory(
    directory: &Path,
    counts: &mut BTreeMap<(String, String, String), usize>,
) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let kind = entry.file_type()?;
        if kind.is_dir() {
            inventory(&path, counts)?;
        } else if kind.is_file()
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("fcw"))
        {
            let bytes = fs::read(&path)?;
            let version = version(bytes.get(..128).unwrap_or(&bytes)).unwrap_or("unknown");
            let stream = bytes
                .get(128..130)
                .map(|p| format!("{:02x} {:02x}", p[0], p[1]))
                .unwrap_or_else(|| "missing".into());
            let result = match fcw::decode_payload(&bytes) {
                Ok(_) => "decoded".into(),
                Err(error) => error.to_string(),
            };
            *counts.entry((version.into(), stream, result)).or_default() += 1;
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_observed_version_header() {
        assert_eq!(
            version(b"FCW (FastCAD for Windows) 6.58.0\r\n\x1a"),
            Some("6.58.0")
        );
        assert_eq!(version(b"FCW (FastCAD for Windows) 6.58.0"), None);
        assert_eq!(version(b"other\r"), None);
    }
}
