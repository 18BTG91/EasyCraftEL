//! Öppna DWG-fil: AutoCAD's binary drawing format, read without any other program.
//! The objects are turned into DXF text, so the DXF import (layers, blocks,
//! attributes, colours, sheets) does the rest.
//!
//! Read: R13, R14 and R2000 (AC1012–AC1015), and R2004, R2010, R2013 and R2018
//! (AC1018, AC1024, AC1027, AC1032: compressed pages), and R2007 (AC1021: Reed–Solomon
//! coded pages with its own compression).
//! Objects: LINE, CIRCLE, ARC, TEXT, ATTRIB, MTEXT, LWPOLYLINE, POLYLINE (2D) with
//! VERTEX, INSERT/MINSERT, DIMENSION (its block), LAYER and BLOCK_HEADER.
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
enum Version {
    R13,
    R14,
    R2000,
    R2004,
    R2007,
    R2010,
    R2013,
    R2018,
}

impl Version {
    fn of(code: &[u8]) -> Option<Self> {
        Some(match code {
            b"AC1012" => Self::R13,
            b"AC1014" => Self::R14,
            b"AC1015" => Self::R2000,
            b"AC1018" => Self::R2004,
            b"AC1021" => Self::R2007,
            b"AC1024" => Self::R2010,
            b"AC1027" => Self::R2013,
            b"AC1032" => Self::R2018,
            _ => return None,
        })
    }
}

/// DWG's bit stream: values packed most significant bit first.
#[derive(Clone)]
struct Bits<'a> {
    data: &'a [u8],
    /// Position in bits.
    at: usize,
}

type Read<T> = Result<T, &'static str>;
const SHORT: &str = "DWG-filen tar slut för tidigt.";

impl<'a> Bits<'a> {
    fn new(data: &'a [u8], byte: usize) -> Self {
        Self { data, at: byte * 8 }
    }

    fn bit(&mut self) -> Read<bool> {
        let byte = *self.data.get(self.at / 8).ok_or(SHORT)?;
        let bit = byte >> (7 - self.at % 8) & 1 == 1;
        self.at += 1;
        Ok(bit)
    }

    fn bits(&mut self, count: u32) -> Read<u32> {
        let mut value = 0;
        for _ in 0..count {
            value = value << 1 | self.bit()? as u32;
        }
        Ok(value)
    }

    fn rc(&mut self) -> Read<u8> {
        if self.at % 8 == 0 {
            let byte = *self.data.get(self.at / 8).ok_or(SHORT)?;
            self.at += 8;
            return Ok(byte);
        }
        Ok(self.bits(8)? as u8)
    }

    fn rs(&mut self) -> Read<u16> {
        Ok(u16::from_le_bytes([self.rc()?, self.rc()?]))
    }

    fn rl(&mut self) -> Read<u32> {
        Ok(u32::from_le_bytes([self.rc()?, self.rc()?, self.rc()?, self.rc()?]))
    }

    fn rd(&mut self) -> Read<f64> {
        let mut bytes = [0; 8];
        for byte in &mut bytes {
            *byte = self.rc()?;
        }
        Ok(f64::from_le_bytes(bytes))
    }

    fn bb(&mut self) -> Read<u32> {
        self.bits(2)
    }

    fn bs(&mut self) -> Read<u16> {
        Ok(match self.bb()? {
            0 => self.rs()?,
            1 => self.rc()? as u16,
            2 => 0,
            _ => 256,
        })
    }

    fn bl(&mut self) -> Read<u32> {
        Ok(match self.bb()? {
            0 => self.rl()?,
            1 => self.rc()? as u32,
            _ => 0,
        })
    }

    fn bll(&mut self) -> Read<u64> {
        let count = self.bits(3)?;
        let mut value = 0u64;
        for shift in 0..count {
            value |= (self.rc()? as u64) << (8 * shift);
        }
        Ok(value)
    }

    fn bd(&mut self) -> Read<f64> {
        Ok(match self.bb()? {
            0 => self.rd()?,
            1 => 1.0,
            _ => 0.0,
        })
    }

    /// DD: a double that only stores the bytes that differ from `default`.
    fn dd(&mut self, default: f64) -> Read<f64> {
        let mut bytes = default.to_le_bytes();
        match self.bb()? {
            0 => {}
            1 => {
                for byte in &mut bytes[0..4] {
                    *byte = self.rc()?;
                }
            }
            2 => {
                bytes[4] = self.rc()?;
                bytes[5] = self.rc()?;
                for byte in &mut bytes[0..4] {
                    *byte = self.rc()?;
                }
            }
            _ => return self.rd(),
        }
        Ok(f64::from_le_bytes(bytes))
    }

    fn point2(&mut self) -> Read<[f64; 2]> {
        Ok([self.rd()?, self.rd()?])
    }

    fn point3(&mut self) -> Read<[f64; 3]> {
        Ok([self.bd()?, self.bd()?, self.bd()?])
    }

    /// BT: thickness, mostly 0.
    fn bt(&mut self, version: Version) -> Read<f64> {
        if version >= Version::R2000 && self.bit()? { Ok(0.0) } else { self.bd() }
    }

    /// BE: extrusion, mostly (0, 0, 1).
    fn be(&mut self, version: Version) -> Read<[f64; 3]> {
        if version >= Version::R2000 && self.bit()? { Ok([0.0, 0.0, 1.0]) } else { self.point3() }
    }

    /// H: a handle reference, its code and value.
    fn handle(&mut self) -> Read<(u8, u64)> {
        let first = self.rc()?;
        let mut value = 0u64;
        for _ in 0..(first & 0x0F) {
            value = value << 8 | self.rc()? as u64;
        }
        Ok((first >> 4, value))
    }

    /// A handle reference resolved against the object's own handle.
    fn reference(&mut self, own: u64) -> Read<u64> {
        let (code, value) = self.handle()?;
        Ok(match code {
            6 => own + 1,
            8 => own.wrapping_sub(1),
            0xA => own + value,
            0xC => own.wrapping_sub(value),
            _ => value,
        })
    }

    /// T (before R2007): a byte string in the drawing's code page.
    fn text8(&mut self) -> Read<String> {
        let length = self.bs()? as usize;
        let mut bytes = Vec::with_capacity(length);
        for _ in 0..length {
            bytes.push(self.rc()?);
        }
        Ok(cp1252(&bytes))
    }

    /// TU (R2007 and later): UTF-16 characters.
    fn text16(&mut self) -> Read<String> {
        let length = self.bs()? as usize;
        let mut units = Vec::with_capacity(length);
        for _ in 0..length {
            units.push(self.rs()?);
        }
        while units.last() == Some(&0) {
            units.pop();
        }
        Ok(String::from_utf16_lossy(&units))
    }

    /// MS: a modular short, from byte-aligned data.
    fn ms(&mut self) -> Read<u32> {
        let mut value = 0u32;
        for shift in [0, 15] {
            let word = self.rs()? as u32;
            value |= (word & 0x7FFF) << shift;
            if word & 0x8000 == 0 {
                return Ok(value);
            }
        }
        Err("DWG-filen har en felaktig objektstorlek.")
    }

    /// UMC: an unsigned modular char.
    fn umc(&mut self) -> Read<u64> {
        let mut value = 0u64;
        for shift in (0..63).step_by(7) {
            let byte = self.rc()? as u64;
            value |= (byte & 0x7F) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
        }
        Err("DWG-filen har ett felaktigt tal.")
    }

    /// MC: a signed modular char.
    fn mc(&mut self) -> Read<i64> {
        let mut value = 0i64;
        for shift in (0..63).step_by(7) {
            let byte = self.rc()? as i64;
            if byte & 0x80 == 0 {
                let magnitude = value | (byte & 0x3F) << shift;
                return Ok(if byte & 0x40 != 0 { -magnitude } else { magnitude });
            }
            value |= (byte & 0x7F) << shift;
        }
        Err("DWG-filen har ett felaktigt tal.")
    }
}

fn cp1252(bytes: &[u8]) -> String {
    const HIGH: [char; 32] = [
        '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}', '\u{90}', '‘', '’', '“',
        '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ',
    ];
    bytes
        .iter()
        .take_while(|byte| **byte != 0)
        .map(|&byte| match byte {
            0x80..=0x9F => HIGH[(byte - 0x80) as usize],
            _ => byte as char,
        })
        .collect()
}

fn u32_at(data: &[u8], at: usize) -> Read<u32> {
    data.get(at..at + 4).map(|bytes| u32::from_le_bytes(bytes.try_into().expect("four bytes"))).ok_or(SHORT)
}

fn u64_at(data: &[u8], at: usize) -> Read<u64> {
    data.get(at..at + 8).map(|bytes| u64::from_le_bytes(bytes.try_into().expect("eight bytes"))).ok_or(SHORT)
}

/// Bytes of compressed data, read one by one.
struct Source<'a> {
    data: &'a [u8],
    at: usize,
}

impl Source<'_> {
    fn next(&mut self) -> Read<u8> {
        let byte = *self.data.get(self.at).ok_or(SHORT)?;
        self.at += 1;
        Ok(byte)
    }

    /// A literal length: (length, the opcode read instead when there is none).
    fn literal(&mut self) -> Read<(usize, u8)> {
        let byte = self.next()?;
        Ok(match byte {
            0x01..=0x0F => (byte as usize + 3, 0),
            0x00 => {
                let mut total = 0x0Fusize;
                loop {
                    let byte = self.next()?;
                    if byte != 0 {
                        break (total + byte as usize + 3, 0);
                    }
                    total += 0xFF;
                }
            }
            _ => (0, byte),
        })
    }

    fn long_count(&mut self) -> Read<usize> {
        let mut byte = self.next()?;
        let mut total = 0usize;
        if byte == 0 {
            total = 0xFF;
            loop {
                byte = self.next()?;
                if byte != 0 {
                    break;
                }
                total += 0xFF;
            }
        }
        Ok(total + byte as usize)
    }

    /// An offset and the literal count in its low bits.
    fn two_byte_offset(&mut self) -> Read<(usize, usize)> {
        let (first, second) = (self.next()? as usize, self.next()? as usize);
        Ok((first >> 2 | second << 6, first & 3))
    }
}

/// The R2004 compression (a kind of LZ77) of section pages.
fn decompress(data: &[u8], size: usize) -> Read<Vec<u8>> {
    let mut out: Vec<u8> = Vec::with_capacity(size);
    let mut source = Source { data, at: 0 };
    let (count, mut opcode) = source.literal()?;
    for _ in 0..count {
        out.push(source.next()?);
    }
    loop {
        if opcode == 0 {
            opcode = match source.next() {
                Ok(byte) => byte,
                Err(_) => break,
            };
        }
        let (bytes, offset, mut literal);
        match opcode {
            0x11 => break,
            0x40..=0xFF => {
                bytes = ((opcode & 0xF0) >> 4) as usize - 1;
                let second = source.next()? as usize;
                offset = second << 2 | ((opcode & 0x0C) >> 2) as usize;
                literal = (opcode & 3) as usize;
            }
            0x21..=0x3F => {
                bytes = opcode as usize - 0x1E;
                (offset, literal) = source.two_byte_offset()?;
            }
            0x20 => {
                bytes = source.long_count()? + 0x21;
                (offset, literal) = source.two_byte_offset()?;
            }
            0x12..=0x1F => {
                bytes = (opcode & 0x0F) as usize + 2;
                let (two, count) = source.two_byte_offset()?;
                (offset, literal) = (two + 0x3FFF, count);
            }
            0x10 => {
                bytes = source.long_count()? + 9;
                let (two, count) = source.two_byte_offset()?;
                (offset, literal) = (two + 0x3FFF, count);
            }
            _ => return Err("DWG-filen har okänd komprimering."),
        }
        opcode = 0;
        if literal == 0 {
            (literal, opcode) = source.literal()?;
        }
        let from = out.len().checked_sub(offset + 1).ok_or("DWG-filen har en felaktig komprimerad sida.")?;
        for index in 0..bytes {
            out.push(out[from + index]);
        }
        for _ in 0..literal {
            out.push(source.next()?);
        }
    }
    if out.len() < size {
        out.resize(size, 0);
    }
    Ok(out)
}

/// The drawing's sections: the handle map and the object data it points into.
struct Sections {
    handles: Vec<u8>,
    objects: Vec<u8>,
}

/// R13–R2000: section locators in the plain file header.
fn sections_r2000(file: &[u8]) -> Read<Sections> {
    let count = u32_at(file, 0x15)? as usize;
    let mut handles = None;
    for index in 0..count.min(16) {
        let at = 0x19 + index * 9;
        let number = *file.get(at).ok_or(SHORT)?;
        let (seeker, size) = (u32_at(file, at + 1)? as usize, u32_at(file, at + 5)? as usize);
        if number == 2 {
            handles = Some(file.get(seeker..seeker + size).ok_or(SHORT)?.to_vec());
        }
    }
    Ok(Sections { handles: handles.ok_or("DWG-filen saknar objektkarta.")?, objects: file.to_vec() })
}

/// R2004 and later: an encrypted header, a page map and compressed pages.
fn sections_r2004(file: &[u8]) -> Read<Sections> {
    let mut header = file.get(0x80..0x80 + 0x6C).ok_or(SHORT)?.to_vec();
    let mut seed: u32 = 1;
    for byte in &mut header {
        seed = seed.wrapping_mul(0x343FD).wrapping_add(0x269EC3);
        *byte ^= (seed >> 16) as u8;
    }
    if !header.starts_with(b"AcFssFcAJMB") {
        return Err("DWG-filens huvud kunde inte läsas.");
    }
    let page_map_address = u64_at(&header, 0x54)? as usize + 0x100;
    let section_map_id = u32_at(&header, 0x5C)?;
    // A system page: 20 bytes of header, then compressed data.
    let system_page = |address: usize| -> Read<Vec<u8>> {
        let size = u32_at(file, address + 4)? as usize;
        let packed = u32_at(file, address + 8)? as usize;
        let compression = u32_at(file, address + 12)?;
        let data = file.get(address + 20..address + 20 + packed).ok_or(SHORT)?;
        if compression == 2 { decompress(data, size) } else { Ok(data.to_vec()) }
    };
    let map = system_page(page_map_address)?;
    let mut pages: HashMap<u32, usize> = HashMap::new();
    let (mut at, mut address) = (0usize, 0x100usize);
    while at + 8 <= map.len() {
        let number = u32_at(&map, at)? as i32;
        let size = u32_at(&map, at + 4)? as usize;
        at += 8;
        if number < 0 {
            at += 16;
        } else if number > 0 {
            pages.insert(number as u32, address);
        }
        address += size;
    }
    let info = system_page(*pages.get(&section_map_id).ok_or("DWG-filen saknar sektionskarta.")?)?;
    let count = u32_at(&info, 0)? as usize;
    let mut at = 20usize;
    let mut found: HashMap<String, Vec<u8>> = HashMap::new();
    for _ in 0..count.min(64) {
        let total = u64_at(&info, at)? as usize;
        let page_count = u32_at(&info, at + 8)? as usize;
        let max_size = u32_at(&info, at + 12)? as usize;
        let compressed = u32_at(&info, at + 20)?;
        let encrypted = u32_at(&info, at + 28)?;
        let name = cp1252(info.get(at + 32..at + 96).ok_or(SHORT)?);
        at += 96;
        let wanted = matches!(name.as_str(), "AcDb:Handles" | "AcDb:AcDbObjects");
        let mut data = if wanted { vec![0u8; total.min(1 << 30)] } else { Vec::new() };
        for _ in 0..page_count {
            let number = u32_at(&info, at)?;
            let start = u64_at(&info, at + 8)? as usize;
            at += 16;
            if !wanted {
                continue;
            }
            if encrypted == 1 {
                return Err("DWG-filen är krypterad.");
            }
            let Some(&page) = pages.get(&number) else { continue };
            // The page header is encrypted with its address.
            let mask = 0x4164_536B_u32 ^ page as u32;
            let packed = (u32_at(file, page + 8)? ^ mask) as usize;
            let raw = file.get(page + 32..page + 32 + packed).ok_or(SHORT)?;
            let page_data = if compressed == 2 { decompress(raw, max_size)? } else { raw.to_vec() };
            let end = start.saturating_add(page_data.len()).min(data.len());
            if start < end {
                data[start..end].copy_from_slice(&page_data[..end - start]);
            }
        }
        if wanted {
            found.insert(name, data);
        }
    }
    Ok(Sections {
        handles: found.remove("AcDb:Handles").ok_or("DWG-filen saknar objektkarta.")?,
        objects: found.remove("AcDb:AcDbObjects").ok_or("DWG-filen saknar objektdata.")?,
    })
}

/// R2007: Reed–Solomon coded blocks are stored interleaved; this puts the
/// data bytes of each block back together (the check bytes are dropped).
fn decode_rs(src: &[u8], blocks: usize, k: usize) -> Vec<u8> {
    let mut out = vec![0u8; blocks * k];
    for block in 0..blocks {
        for index in 0..k {
            out[block * k + index] = src.get(index * blocks + block).copied().unwrap_or(0);
        }
    }
    out
}

/// R2007 literal runs are stored with their 8-byte groups in reverse order.
fn copy_literal(out: &mut Vec<u8>, s: &[u8]) {
    let mut s = s;
    while s.len() >= 32 {
        for range in [24..32, 16..24, 8..16, 0..8] {
            out.extend_from_slice(&s[range]);
        }
        s = &s[32..];
    }
    let c1 = |out: &mut Vec<u8>, o: usize| out.push(s[o]);
    let c2 = |out: &mut Vec<u8>, o: usize| out.extend([s[o + 1], s[o]]);
    let c3 = |out: &mut Vec<u8>, o: usize| out.extend([s[o + 2], s[o + 1], s[o]]);
    let c4 = |out: &mut Vec<u8>, o: usize| out.extend_from_slice(&s[o..o + 4]);
    let c8 = |out: &mut Vec<u8>, o: usize| out.extend_from_slice(&s[o..o + 8]);
    let c16 = |out: &mut Vec<u8>, o: usize| {
        out.extend_from_slice(&s[o + 8..o + 16]);
        out.extend_from_slice(&s[o..o + 8]);
    };
    match s.len() {
        0 => {}
        1 => c1(out, 0),
        2 => c2(out, 0),
        3 => c3(out, 0),
        4 => c4(out, 0),
        5 => { c1(out, 4); c4(out, 0) }
        6 => { c1(out, 5); c4(out, 1); c1(out, 0) }
        7 => { c2(out, 5); c4(out, 1); c1(out, 0) }
        8 => c8(out, 0),
        9 => { c1(out, 8); c8(out, 0) }
        10 => { c1(out, 9); c8(out, 1); c1(out, 0) }
        11 => { c2(out, 9); c8(out, 1); c1(out, 0) }
        12 => { c4(out, 8); c8(out, 0) }
        13 => { c1(out, 12); c4(out, 8); c8(out, 0) }
        14 => { c1(out, 13); c4(out, 9); c8(out, 1); c1(out, 0) }
        15 => { c2(out, 13); c4(out, 9); c8(out, 1); c1(out, 0) }
        16 => c16(out, 0),
        17 => { c8(out, 9); c1(out, 8); c8(out, 0) }
        18 => { c1(out, 17); c16(out, 1); c1(out, 0) }
        19 => { c3(out, 16); c16(out, 0) }
        20 => { c4(out, 16); c16(out, 0) }
        21 => { c1(out, 20); c4(out, 16); c16(out, 0) }
        22 => { c2(out, 20); c4(out, 16); c16(out, 0) }
        23 => { c3(out, 20); c4(out, 16); c16(out, 0) }
        24 => { c8(out, 16); c16(out, 0) }
        25 => { c8(out, 17); c1(out, 16); c16(out, 0) }
        26 => { c1(out, 25); c8(out, 17); c1(out, 16); c16(out, 0) }
        27 => { c2(out, 25); c8(out, 17); c1(out, 16); c16(out, 0) }
        28 => { c4(out, 24); c8(out, 16); c16(out, 0) }
        29 => { c1(out, 28); c4(out, 24); c8(out, 16); c16(out, 0) }
        30 => { c2(out, 28); c4(out, 24); c8(out, 16); c16(out, 0) }
        _ => { c1(out, 30); c4(out, 26); c8(out, 18); c16(out, 2); c2(out, 0) }
    }
}

/// R2007 compression: a back reference's length and distance.
fn r2007_instruction(src: &[u8], at: &mut usize, opcode: &mut u8) -> Read<(usize, usize)> {
    let mut next = || -> Read<usize> {
        let byte = *src.get(*at).ok_or(SHORT)?;
        *at += 1;
        Ok(byte as usize)
    };
    let op = *opcode as usize;
    Ok(match op >> 4 {
        0 => {
            let mut length = (op & 0xf) + 0x13;
            let offset = next()?;
            let byte = next()?;
            *opcode = byte as u8;
            length += (byte >> 3) & 0x10;
            (length, ((byte & 0x78) << 5) + 1 + offset)
        }
        1 => {
            let length = (op & 0xf) + 3;
            let offset = next()?;
            let byte = next()?;
            *opcode = byte as u8;
            (length, ((byte & 0xf8) << 5) + 1 + offset)
        }
        2 => {
            let mut offset = next()?;
            offset |= next()? << 8;
            let mut length = op & 7;
            if op & 8 == 0 {
                let byte = next()?;
                *opcode = byte as u8;
                length += byte & 0xf8;
            } else {
                offset += 1;
                length += next()? << 3;
                let byte = next()?;
                *opcode = byte as u8;
                length += ((byte & 0xf8) << 8) + 0x100;
            }
            (length, offset)
        }
        _ => {
            let length = op >> 4;
            let offset = op & 15;
            let byte = next()?;
            *opcode = byte as u8;
            (length, ((byte & 0xf8) << 1) + offset + 1)
        }
    })
}

/// R2007 decompression (a different scheme than R2004's).
fn decompress_r2007(src: &[u8], size: usize) -> Read<Vec<u8>> {
    const BAD: &str = "DWG-filen har en felaktig komprimerad sida.";
    let mut out: Vec<u8> = Vec::with_capacity(size);
    let mut at = 0usize;
    let mut opcode = *src.first().ok_or(SHORT)?;
    at += 1;
    let mut length = 0usize;
    if opcode & 0xf0 == 0x20 {
        at += 2;
        length = (*src.get(at).ok_or(SHORT)? & 7) as usize;
        at += 1;
    }
    while at < src.len() {
        if length == 0 {
            length = opcode as usize + 8;
            if length == 0x17 {
                let n = *src.get(at).ok_or(SHORT)? as usize;
                at += 1;
                length += n;
                if n == 0xff {
                    loop {
                        let n = u16::from_le_bytes([*src.get(at).ok_or(SHORT)?, *src.get(at + 1).ok_or(SHORT)?]) as usize;
                        at += 2;
                        length += n;
                        if n != 0xffff {
                            break;
                        }
                    }
                }
            }
        }
        let literal = src.get(at..at + length).ok_or(BAD)?;
        copy_literal(&mut out, literal);
        at += length;
        if at >= src.len() {
            break;
        }
        opcode = src[at];
        at += 1;
        let (mut count, mut offset) = r2007_instruction(src, &mut at, &mut opcode)?;
        loop {
            let from = out.len().checked_sub(offset).ok_or(BAD)?;
            for index in 0..count {
                out.push(out[from + index]);
            }
            if out.len() > size {
                return Err(BAD);
            }
            length = (opcode & 7) as usize;
            if length != 0 || at >= src.len() {
                break;
            }
            opcode = src[at];
            at += 1;
            if opcode >> 4 == 0 {
                break;
            }
            if opcode >> 4 == 0xf {
                opcode &= 0xf;
            }
            (count, offset) = r2007_instruction(src, &mut at, &mut opcode)?;
        }
        if out.len() > size {
            return Err(BAD);
        }
    }
    out.resize(size, 0);
    Ok(out)
}

fn i64_at(data: &[u8], at: usize) -> Read<i64> {
    Ok(u64_at(data, at)? as i64)
}

/// R2007: a Reed–Solomon coded file header, page map and section map.
fn sections_r2007(file: &[u8]) -> Read<Sections> {
    let encoded = file.get(0x80..0x80 + 0x3d8).ok_or(SHORT)?;
    let plain = decode_rs(encoded, 3, 239);
    let packed = u32_at(&plain, 24)? as i32;
    let header = if packed > 0 {
        decompress_r2007(plain.get(32..32 + packed as usize).ok_or(SHORT)?, 0x110)?
    } else {
        plain.get(32..32 + 0x110).ok_or(SHORT)?.to_vec()
    };
    let field = |index: usize| i64_at(&header, index * 8);
    if field(0)? != 0x70 {
        return Err("DWG-filens huvud kunde inte läsas.");
    }
    let system_page = |address: usize, packed: i64, size: i64, correction: i64| -> Read<Vec<u8>> {
        if !(0..1 << 28).contains(&packed) || !(0..1 << 28).contains(&size) || !(1..64).contains(&correction) {
            return Err("DWG-filens sidkarta kunde inte läsas.");
        }
        let pre = ((packed as usize + 7) & !7) * correction as usize;
        let blocks = (pre + 238) / 239;
        let page_size = (blocks * 255 + 7) & !7;
        let raw = file.get(address..address.saturating_add(page_size)).ok_or(SHORT)?;
        let data = decode_rs(raw, blocks, 239);
        if packed < size {
            decompress_r2007(&data[..pre.min(packed as usize)], size as usize)
        } else {
            Ok(data[..(size as usize).min(data.len())].to_vec())
        }
    };
    let map = system_page(0x480usize.saturating_add(field(7)? as usize), field(10)?, field(11)?, field(3)?)?;
    // Page number to (file address, stored size).
    let mut pages: HashMap<i64, (usize, usize)> = HashMap::new();
    let (mut at, mut address) = (0usize, 0x480usize);
    while at + 16 <= map.len() {
        let size = i64_at(&map, at)?;
        let id = i64_at(&map, at + 8)?;
        at += 16;
        if size <= 0 {
            break;
        }
        pages.insert(id.abs(), (address, size as usize));
        address = address.saturating_add(size as usize);
    }
    // The section map's page: field 24 in the known layout, 23 as a fallback.
    let section_page = [24usize, 23]
        .iter()
        .find_map(|&index| field(index).ok().and_then(|id| pages.get(&id).copied()))
        .ok_or("DWG-filen saknar sektionskarta.")?;
    let info = system_page(section_page.0, field(22)?, field(25)?, field(27)?)?;
    let mut found: HashMap<String, Vec<u8>> = HashMap::new();
    let mut at = 0usize;
    while at + 64 <= info.len() {
        let total = i64_at(&info, at)?;
        let encrypted = i64_at(&info, at + 16)?;
        let name_length = i64_at(&info, at + 32)? as usize;
        let page_count = i64_at(&info, at + 56)? as usize;
        at += 64;
        let name_bytes = info.get(at..at.saturating_add(name_length)).ok_or(SHORT)?;
        at += name_length;
        let units: Vec<u16> = name_bytes.chunks_exact(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]])).collect();
        let name: String = char::decode_utf16(units).map(|c| c.unwrap_or('?')).filter(|&c| c != '\0').collect();
        let wanted = matches!(name.as_str(), "AcDb:Handles" | "AcDb:AcDbObjects");
        if wanted && encrypted == 1 {
            return Err("DWG-filen är krypterad.");
        }
        let mut data = if wanted { vec![0u8; (total.max(0) as usize).min(1 << 30)] } else { Vec::new() };
        for _ in 0..page_count.min(1 << 20) {
            let start = i64_at(&info, at)? as usize;
            let id = i64_at(&info, at + 16)?;
            let size = i64_at(&info, at + 24)?;
            let packed = i64_at(&info, at + 32)?;
            at += 56;
            if !wanted {
                continue;
            }
            let &(address, stored) = pages.get(&id).ok_or("DWG-filen saknar en datasida.")?;
            if !(0..1 << 28).contains(&packed) || !(0..1 << 28).contains(&size) {
                return Err("DWG-filen har en felaktig datasida.");
            }
            let pre = (packed as usize + 7) & !7;
            let blocks = (pre + 250) / 251;
            let raw = file.get(address..address.saturating_add(stored)).ok_or(SHORT)?;
            let decoded = decode_rs(raw, blocks, 251);
            let page_data = if packed < size {
                decompress_r2007(&decoded[..pre.min(packed as usize)], size as usize)?
            } else {
                decoded[..(size as usize).min(decoded.len())].to_vec()
            };
            let end = start.saturating_add(page_data.len()).min(data.len());
            if start < end {
                data[start..end].copy_from_slice(&page_data[..end - start]);
            }
        }
        if wanted {
            found.insert(name, data);
        }
    }
    Ok(Sections {
        handles: found.remove("AcDb:Handles").ok_or("DWG-filen saknar objektkarta.")?,
        objects: found.remove("AcDb:AcDbObjects").ok_or("DWG-filen saknar objektdata.")?,
    })
}

/// The handle map: each object's handle and where its data starts.
fn object_map(handles: &[u8]) -> Read<BTreeMap<u64, usize>> {
    let mut map = BTreeMap::new();
    let mut at = 0usize;
    while at + 2 <= handles.len() {
        let size = u16::from_be_bytes([handles[at], handles[at + 1]]) as usize;
        if size <= 2 {
            break;
        }
        // Each part counts from zero again.
        let (mut handle, mut location) = (0u64, 0i64);
        let mut bits = Bits::new(handles, at + 2);
        let end = (at + size).min(handles.len());
        while bits.at / 8 < end {
            handle = handle.wrapping_add(bits.umc()?);
            location += bits.mc()?;
            map.insert(handle, location.max(0) as usize);
        }
        at = end + 2;
    }
    Ok(map)
}

/// What is kept of an object for the DXF text.
#[derive(Debug, Clone)]
enum Kind {
    Layer { name: String, color: i32 },
    Block { name: String, base: [f64; 2] },
    Entity(Entity),
}

#[derive(Debug, Clone)]
struct Entity {
    /// DXF group codes and values, the kind first.
    codes: Vec<(u16, String)>,
    /// Model space (2), paper space (1) or owned by `owner` (0).
    mode: u32,
    owner: u64,
    layer: u64,
    color: i32,
    /// INSERT and DIMENSION: the block header they show.
    block: Option<u64>,
}

fn number(value: f64) -> String {
    let text = format!("{value:.6}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0".into() } else { text.into() }
}

/// The 64-flag, xref index (before R2007) and xref-dependent flag of a table entry.
fn table_entry_flags(bits: &mut Bits, version: Version) -> Read<()> {
    bits.bit()?;
    if version < Version::R2007 {
        bits.bs()?;
    }
    bits.bit()?;
    Ok(())
}

/// One object of the drawing, read from its address.
fn read_object(data: &[u8], address: usize, version: Version) -> Read<Option<(u64, Kind)>> {
    let mut bits = Bits::new(data, address);
    let size = bits.ms()? as usize;
    let mut handle_bits = 0usize;
    if version >= Version::R2010 {
        handle_bits = bits.umc()? as usize;
    }
    let start = bits.at;
    let kind = if version >= Version::R2010 {
        match bits.bb()? {
            0 => bits.rc()? as u16,
            1 => bits.rc()? as u16 + 0x1F0,
            _ => bits.rs()?,
        }
    } else {
        bits.bs()?
    };
    let data_bits = match version {
        Version::R13 | Version::R14 => 0,
        _ if version >= Version::R2010 => (size * 8).saturating_sub(handle_bits),
        _ => bits.rl()? as usize,
    };
    let mut handles_at = start + data_bits;
    // R2007 and later keep the texts in a stream at the end of the data.
    let mut strings: Option<Bits> = None;
    if version >= Version::R2007 && handles_at > start + 1 {
        let mut probe = Bits { data, at: handles_at - 1 };
        if probe.bit()? {
            probe.at = handles_at - 1 - 16;
            let mut length = probe.rs()? as usize;
            let mut begin = handles_at - 1 - 16;
            if length & 0x8000 != 0 {
                probe.at = handles_at - 1 - 32;
                let high = probe.rs()? as usize;
                length = (length & 0x7FFF) | high << 15;
                begin = handles_at - 1 - 32;
            }
            strings = Some(Bits { data, at: begin.checked_sub(length).ok_or(SHORT)? });
        }
    }
    let mut text = |bits: &mut Bits| -> Read<String> {
        match &mut strings {
            Some(stream) => stream.text16(),
            None if version >= Version::R2007 => Ok(String::new()),
            None => bits.text8(),
        }
    };
    let own = bits.handle()?.1;
    // Extended data.
    loop {
        let length = bits.bs()? as usize;
        if length == 0 {
            break;
        }
        bits.handle()?;
        bits.at += length * 8;
    }
    let entity = matches!(kind, 1..=41 | 44 | 45 | 77 | 78);
    if !entity {
        // R13 and R14 give the data's size here.
        if version <= Version::R14 {
            handles_at = start + bits.rl()? as usize;
        }
        // Other objects: reactors, (no xdictionary, binary data flags), own data.
        bits.bl()?;
        if version >= Version::R2004 {
            bits.bit()?;
        }
        if version >= Version::R2013 {
            bits.bit()?;
        }
        return Ok(match kind {
            51 => {
                let name = text(&mut bits)?;
                table_entry_flags(&mut bits, version)?;
                if version >= Version::R2000 {
                    bits.bs()?;
                } else {
                    for _ in 0..4 {
                        bits.bit()?;
                    }
                }
                let mut color = bits.bs()? as i16 as i32;
                if version >= Version::R2004 {
                    // The colour as method and value: 0xC3 means a colour number.
                    let rgb = bits.bl()?;
                    if rgb >> 24 == 0xC3 {
                        color = if color < 0 { -((rgb & 0xFF) as i32) } else { (rgb & 0xFF) as i32 };
                    }
                }
                Some((own, Kind::Layer { name, color }))
            }
            49 => {
                let name = text(&mut bits)?;
                table_entry_flags(&mut bits, version)?;
                let _anonymous = bits.bit()?;
                let _attributes = bits.bit()?;
                let xref = bits.bit()?;
                let overlaid = bits.bit()?;
                if version >= Version::R2000 {
                    bits.bit()?;
                }
                if version >= Version::R2004 && !xref && !overlaid {
                    bits.bl()?;
                }
                let base = bits.point3()?;
                Some((own, Kind::Block { name, base: [base[0], base[1]] }))
            }
            _ => None,
        });
    }
    // Entities: a picture, then the data all entities have.
    if bits.bit()? {
        let length = if version >= Version::R2010 { bits.bll()? as usize } else { bits.rl()? as usize };
        bits.at += length * 8;
    }
    if version <= Version::R14 {
        handles_at = start + bits.rl()? as usize;
    }
    let mode = bits.bb()?;
    let reactors = bits.bl()?;
    let mut xdictionary = true;
    if version >= Version::R2004 {
        xdictionary = !bits.bit()?;
    }
    if version >= Version::R2013 {
        bits.bit()?;
    }
    let mut by_layer_linetype = false;
    if version <= Version::R14 {
        by_layer_linetype = bits.bit()?;
    }
    let mut no_links = true;
    if version <= Version::R2000 {
        no_links = bits.bit()?;
    }
    let color = if version >= Version::R2004 {
        let raw = bits.bs()?;
        let flags = raw >> 8;
        if flags & 0x80 != 0 {
            bits.bl()?;
        }
        if flags & 0x20 != 0 {
            bits.bl()?;
        }
        (raw & 0x1FF) as i32
    } else {
        bits.bs()? as i16 as i32
    };
    bits.bd()?;
    let (mut linetype_flags, mut plotstyle_flags, mut material_flags) = (0, 0, 0);
    if version >= Version::R2000 {
        linetype_flags = bits.bb()?;
        plotstyle_flags = bits.bb()?;
    }
    if version >= Version::R2007 {
        material_flags = bits.bb()?;
        bits.rc()?;
    }
    if version >= Version::R2010 {
        bits.bit()?;
        bits.bit()?;
        bits.bit()?;
    }
    bits.bs()?;
    if version >= Version::R2000 {
        bits.rc()?;
    }
    // The handles of the common data.
    let mut refs = Bits { data, at: handles_at };
    let owner = if mode == 0 { refs.reference(own)? } else { 0 };
    for _ in 0..reactors.min(10_000) {
        refs.reference(own)?;
    }
    if xdictionary {
        refs.reference(own)?;
    }
    let layer;
    if version <= Version::R14 {
        layer = refs.reference(own)?;
        if !by_layer_linetype {
            refs.reference(own)?;
        }
        if !no_links {
            refs.reference(own)?;
            refs.reference(own)?;
        }
    } else {
        if !no_links {
            refs.reference(own)?;
            refs.reference(own)?;
        }
        layer = refs.reference(own)?;
        if linetype_flags == 3 {
            refs.reference(own)?;
        }
        if version >= Version::R2007 && material_flags == 3 {
            refs.reference(own)?;
        }
        if plotstyle_flags == 3 {
            refs.reference(own)?;
        }
    }
    let mut codes: Vec<(u16, String)> = Vec::new();
    let mut put = |code: u16, value: String| codes.push((code, value));
    let mut block = None;
    // Extrusion (0, 0, -1) mirrors the object's own x axis.
    let flip = |extrusion: [f64; 3], x: f64| if extrusion[2] < 0.0 { -x } else { x };
    let name = match kind {
        19 => {
            let (x1, x2, y1, y2) = if version >= Version::R2000 {
                let z_zero = bits.bit()?;
                let x1 = bits.rd()?;
                let x2 = bits.dd(x1)?;
                let y1 = bits.rd()?;
                let y2 = bits.dd(y1)?;
                if !z_zero {
                    let z = bits.rd()?;
                    bits.dd(z)?;
                }
                (x1, x2, y1, y2)
            } else {
                let (a, b) = (bits.point3()?, bits.point3()?);
                (a[0], b[0], a[1], b[1])
            };
            for (code, value) in [(10, x1), (20, y1), (11, x2), (21, y2)] {
                put(code, number(value));
            }
            "LINE"
        }
        17 | 18 => {
            let centre = bits.point3()?;
            let radius = bits.bd()?;
            bits.bt(version)?;
            let extrusion = bits.be(version)?;
            put(10, number(flip(extrusion, centre[0])));
            put(20, number(centre[1]));
            put(40, number(radius));
            if kind == 17 {
                let (from, to) = (bits.bd()?.to_degrees(), bits.bd()?.to_degrees());
                let (from, to) = if extrusion[2] < 0.0 { (180.0 - to, 180.0 - from) } else { (from, to) };
                put(50, number(from));
                put(51, number(to));
                "ARC"
            } else {
                "CIRCLE"
            }
        }
        1..=3 => {
            let (at, height, angle, value) = if version >= Version::R2000 {
                let flags = bits.rc()?;
                if flags & 1 == 0 {
                    bits.rd()?;
                }
                let at = bits.point2()?;
                if flags & 2 == 0 {
                    bits.dd(at[0])?;
                    bits.dd(at[1])?;
                }
                bits.be(version)?;
                bits.bt(version)?;
                if flags & 4 == 0 {
                    bits.rd()?;
                }
                let angle = if flags & 8 == 0 { bits.rd()? } else { 0.0 };
                let height = bits.rd()?;
                if flags & 0x10 == 0 {
                    bits.rd()?;
                }
                let value = text(&mut bits)?;
                (at, height, angle, value)
            } else {
                bits.bd()?;
                let at = bits.point2()?;
                bits.point2()?;
                bits.point3()?;
                bits.bd()?;
                bits.bd()?;
                let angle = bits.bd()?;
                let height = bits.bd()?;
                bits.bd()?;
                (at, height, angle, text(&mut bits)?)
            };
            put(10, number(at[0]));
            put(20, number(at[1]));
            put(40, number(height));
            put(1, value);
            put(50, number(angle.to_degrees()));
            match kind {
                1 => "TEXT",
                2 => "ATTRIB",
                _ => "ATTDEF",
            }
        }
        44 => {
            let at = bits.point3()?;
            bits.point3()?;
            let axis = bits.point3()?;
            bits.bd()?;
            if version >= Version::R2007 {
                bits.bd()?;
            }
            let height = bits.bd()?;
            bits.bs()?;
            bits.bs()?;
            bits.bd()?;
            bits.bd()?;
            let value = text(&mut bits)?;
            put(10, number(at[0]));
            put(20, number(at[1]));
            put(40, number(height));
            put(1, value);
            put(50, number(axis[1].atan2(axis[0]).to_degrees()));
            "MTEXT"
        }
        77 => {
            let flags = bits.bs()?;
            if flags & 4 != 0 {
                bits.bd()?;
            }
            if flags & 8 != 0 {
                bits.bd()?;
            }
            if flags & 2 != 0 {
                bits.bd()?;
            }
            let extrusion = if flags & 1 != 0 { bits.point3()? } else { [0.0, 0.0, 1.0] };
            let count = bits.bl()? as usize;
            let bulges = if flags & 16 != 0 { bits.bl()? as usize } else { 0 };
            if version >= Version::R2010 && flags & 1024 != 0 {
                bits.bl()?;
            }
            if flags & 32 != 0 {
                bits.bl()?;
            }
            let mut points: Vec<[f64; 2]> = Vec::with_capacity(count.min(100_000));
            for index in 0..count.min(100_000) {
                let point = if index == 0 || version < Version::R2000 {
                    bits.point2()?
                } else {
                    let last = points[index - 1];
                    [bits.dd(last[0])?, bits.dd(last[1])?]
                };
                points.push(point);
            }
            let mut bulge_values = Vec::new();
            for _ in 0..bulges.min(100_000) {
                bulge_values.push(bits.bd()?);
            }
            put(90, points.len().to_string());
            put(70, if flags & 512 != 0 { "1".into() } else { "0".into() });
            for (index, point) in points.iter().enumerate() {
                put(10, number(flip(extrusion, point[0])));
                put(20, number(point[1]));
                if let Some(bulge) = bulge_values.get(index) {
                    put(42, number(if extrusion[2] < 0.0 { -bulge } else { *bulge }));
                }
            }
            "LWPOLYLINE"
        }
        15 => {
            let flags = bits.bs()?;
            put(70, (flags & 1).to_string());
            put(66, "1".into());
            "POLYLINE"
        }
        10 => {
            bits.rc()?;
            let point = bits.point3()?;
            let start = bits.bd()?;
            if start >= 0.0 {
                bits.bd()?;
            }
            let bulge = bits.bd()?;
            put(10, number(point[0]));
            put(20, number(point[1]));
            put(42, number(bulge));
            "VERTEX"
        }
        7 | 8 => {
            let at = bits.point3()?;
            let scale = if version >= Version::R2000 {
                match bits.bb()? {
                    3 => [1.0, 1.0],
                    1 => [1.0, bits.dd(1.0)?],
                    2 => {
                        let x = bits.rd()?;
                        [x, x]
                    }
                    _ => {
                        let x = bits.rd()?;
                        let y = bits.dd(x)?;
                        bits.dd(x)?;
                        [x, y]
                    }
                }
            } else {
                let scale = bits.point3()?;
                [scale[0], scale[1]]
            };
            let angle = bits.bd()?.to_degrees();
            let extrusion = bits.point3()?;
            // The block it shows is the first handle after the common ones.
            block = Some(refs.reference(own)?);
            if extrusion[2] < 0.0 {
                put(10, number(-at[0]));
                put(41, number(-scale[0]));
                put(50, number(180.0 - angle));
            } else {
                put(10, number(at[0]));
                put(41, number(scale[0]));
                put(50, number(angle));
            }
            put(20, number(at[1]));
            put(42, number(scale[1]));
            "INSERT"
        }
        20..=26 => {
            // Its geometry is an anonymous block: dimension style, then the block.
            refs.reference(own)?;
            block = Some(refs.reference(own)?);
            "DIMENSION"
        }
        _ => return Ok(None),
    };
    let mut entity = Entity { codes: vec![(0, name.into())], mode, owner, layer, color, block };
    entity.codes.extend(codes);
    Ok(Some((own, Kind::Entity(entity))))
}

/// The drawing as DXF text for the DXF import.
pub fn to_dxf(file: &[u8]) -> Result<String, &'static str> {
    let version = Version::of(file.get(0..6).ok_or("Filen är inte en DWG-fil.")?)
        .ok_or("Filen är inte en DWG-fil, eller en DWG-version som inte kan läsas.")?;
    let sections = match version {
        Version::R2007 => sections_r2007(file)?,
        _ if version >= Version::R2004 => sections_r2004(file)?,
        _ => sections_r2000(file)?,
    };
    let map = object_map(&sections.handles)?;
    let mut objects: BTreeMap<u64, Kind> = BTreeMap::new();
    for (&handle, &address) in &map {
        // One unreadable object does not stop the rest.
        if let Ok(Some((own, kind))) = read_object(&sections.objects, address, version) {
            objects.insert(if own == 0 { handle } else { own }, kind);
        }
    }
    Ok(write_dxf(&objects))
}

fn write_dxf(objects: &BTreeMap<u64, Kind>) -> String {
    let layer_name = |handle: u64| match objects.get(&handle) {
        Some(Kind::Layer { name, .. }) => name.clone(),
        _ => "0".into(),
    };
    let block_name = |handle: u64| match objects.get(&handle) {
        Some(Kind::Block { name, .. }) => Some(name.clone()),
        _ => None,
    };
    let entities: Vec<(u64, &Entity)> = objects
        .iter()
        .filter_map(|(handle, kind)| match kind {
            Kind::Entity(entity) => Some((*handle, entity)),
            _ => None,
        })
        .collect();
    let owned = |owner: u64| -> Vec<(u64, &Entity)> {
        entities.iter().filter(|(_, entity)| entity.mode == 0 && entity.owner == owner).copied().collect()
    };
    let head = |out: &mut String, entity: &Entity| {
        for (code, value) in &entity.codes {
            let _ = writeln!(out, "{code}\n{value}");
            if *code == 0 {
                let _ = writeln!(out, "8\n{}", layer_name(entity.layer));
                if entity.color != 256 {
                    let _ = writeln!(out, "62\n{}", entity.color);
                }
                if let Some(name) = entity.block.and_then(block_name) {
                    let _ = writeln!(out, "2\n{name}");
                }
            }
        }
    };
    let write = |out: &mut String, handle: u64, entity: &Entity| {
        head(out, entity);
        // A polyline's vertices and an insert's attributes follow it.
        let followers = owned(handle);
        for (_, follower) in &followers {
            head(out, follower);
        }
        if entity.codes.first().is_some_and(|(_, kind)| kind == "POLYLINE") {
            out.push_str("0\nSEQEND\n");
        }
    };
    let mut out = String::from("0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLAYER\n");
    for kind in objects.values() {
        if let Kind::Layer { name, color } = kind {
            let _ = writeln!(out, "0\nLAYER\n2\n{name}\n62\n{color}");
        }
    }
    out.push_str("0\nENDTAB\n0\nENDSEC\n0\nSECTION\n2\nBLOCKS\n");
    let space = |name: &str| {
        let name = name.to_ascii_uppercase();
        name.starts_with("*MODEL_SPACE") || name.starts_with("*PAPER_SPACE")
    };
    for (handle, kind) in objects {
        let Kind::Block { name, base } = kind else { continue };
        if space(name) {
            continue;
        }
        let _ = writeln!(out, "0\nBLOCK\n2\n{name}\n10\n{}\n20\n{}", number(base[0]), number(base[1]));
        for (entity_handle, entity) in owned(*handle) {
            write(&mut out, entity_handle, entity);
        }
        out.push_str("0\nENDBLK\n");
    }
    out.push_str("0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");
    // Model space: marked so, or (R2004 and later) owned by its block.
    let model: Vec<u64> = objects
        .iter()
        .filter_map(|(handle, kind)| match kind {
            Kind::Block { name, .. } if name.eq_ignore_ascii_case("*Model_Space") => Some(*handle),
            _ => None,
        })
        .collect();
    for (handle, entity) in &entities {
        if entity.mode == 2 || (entity.mode == 0 && model.contains(&entity.owner)) {
            write(&mut out, *handle, entity);
        }
    }
    out.push_str("0\nENDSEC\n0\nEOF\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_and_numbers() {
        // BS 01 + RC 5; BD 01 = 1.0; BB 10.
        let data = [0b0100_0001, 0b0101_1000];
        let mut bits = Bits::new(&data, 0);
        assert_eq!(bits.bs().unwrap(), 5);
        assert_eq!(bits.bd().unwrap(), 1.0);
        assert_eq!(bits.bb().unwrap(), 2);
        // Modular chars: 0x82 0x01 = 130; a signed one with 0x40 is negative.
        let mut bits = Bits::new(&[0x82, 0x01, 0x45], 0);
        assert_eq!(bits.umc().unwrap(), 130);
        assert_eq!(bits.mc().unwrap(), -5);
        assert_eq!(number(-0.0), "0");
        assert_eq!(number(12.5), "12.5");
    }

    #[test]
    fn literal_pages_decompress() {
        // Literal run of 4 ("ABCD"), then copy 3 from 4 back, then end (0x11).
        let packed = [0x01, b'A', b'B', b'C', b'D', 0x21, 0x0C, 0x00, 0x11];
        let out = decompress(&packed, 0).unwrap();
        assert_eq!(&out, b"ABCDABC");
    }
}

#[cfg(test)]
mod files {
    use super::*;

    /// Test drawings written by LibreDWG from one small DXF (a line on layer Vagg,
    /// a circle, an arc, a text, a polyline and a rotated block UTTAG) and one big
    /// one (3000 lines, a closed POLYLINE, MTEXT, Swedish letters, a mirrored arc,
    /// a block with an attribute, a dimension).
    fn read(name: &str) -> String {
        let file = std::fs::read(format!("{}/src/bin/dwg/testdata/{name}.dwg", env!("CARGO_MANIFEST_DIR"))).unwrap();
        to_dxf(&file).unwrap_or_else(|error| panic!("{name}: {error}"))
    }

    fn count(text: &str, kind: &str) -> usize {
        text.lines().collect::<Vec<_>>().chunks(2).filter(|pair| pair[0] == "0" && pair[1] == kind).count()
    }

    #[test]
    fn every_version_gives_the_same_drawing() {
        for name in ["r14", "r2000", "r2004", "r2007", "r2010", "r2018"] {
            let text = read(name);
            for (kind, wanted) in [("LINE", 2), ("CIRCLE", 2), ("ARC", 1), ("TEXT", 1), ("LWPOLYLINE", 1), ("INSERT", 1), ("BLOCK", 1)] {
                assert_eq!(count(&text, kind), wanted, "{name} {kind}\n{text}");
            }
            let flat = text.replace('\n', "|");
            assert!(flat.contains("LAYER|2|Vagg|62|1"), "{name}: {flat}");
            assert!(flat.contains("LINE|8|Vagg|10|0|20|0|11|100|21|50"), "{name}: {flat}");
            assert!(flat.contains("ARC|8|0|10|300|20|0|40|40|50|0|51|90"), "{name}");
            assert!(flat.contains("1|Hej EasyEL"), "{name}");
            assert!(flat.contains("INSERT|8|0|2|UTTAG|10|400|41|1|50|90|20|400"), "{name}");
            assert!(flat.contains("BLOCK|2|UTTAG|10|0|20|0|0|CIRCLE"), "{name}");
        }
    }

    #[test]
    fn big_drawings_with_blocks_attributes_and_swedish_texts() {
        for name in ["big_r2004", "big_r2007", "big_r2018"] {
            let text = read(name);
            assert_eq!(count(&text, "LINE"), 3003, "{name}");
            assert_eq!((count(&text, "POLYLINE"), count(&text, "VERTEX"), count(&text, "SEQEND")), (1, 3, 1));
            let flat = text.replace('\n', "|");
            assert!(flat.contains("Kök och förråd"), "{name}");
            assert!(flat.contains("1|Åäö ÅÄÖ"), "{name}");
            // Its attribute follows the insert; the dimension shows its block.
            assert!(flat.contains("INSERT|8|0|2|LAMPA|10|1000|41|1|50|0|20|1000|42|1|0|ATTRIB|8|0|10|1012|20|1000|40|3|1|L1"), "{name}");
            assert!(flat.contains("DIMENSION|8|0|2|*D1"), "{name}");
            assert!(flat.contains("BLOCK|2|*D1|10|0|20|0"), "{name}");
            // Extrusion (0, 0, -1): the arc mirrored to the other side.
            assert!(flat.contains("ARC|8|0|10|-500|20|500|40|50|50|90|51|180"), "{name}");
        }
    }

    #[test]
    fn other_files_are_refused_with_a_reason() {
        let r2007 = std::fs::read(format!("{}/src/bin/dwg/testdata/r2007.dwg", env!("CARGO_MANIFEST_DIR"))).unwrap();
        // Cut short or damaged files give an error, never a crash.
        for end in [0x100, 0x500, r2007.len() / 2] {
            assert!(to_dxf(&r2007[..end]).is_err(), "{end}");
        }
        let mut damaged = r2007.clone();
        for byte in &mut damaged[0x480..] {
            *byte = byte.wrapping_mul(31).wrapping_add(7);
        }
        let _ = to_dxf(&damaged);
        assert!(to_dxf(b"AC1012").is_err());
        assert!(to_dxf(b"0\nSECTION").is_err());
        assert!(to_dxf(b"AC1015").is_err());
    }
}
