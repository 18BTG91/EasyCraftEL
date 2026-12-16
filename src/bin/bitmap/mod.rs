//! Windows bitmaps (BMP) as EasyEL embeds them in drawings, e.g. the house an
//! exercise asks you to trace. Uncompressed 8-, 24- and 32-bit images.

/// Width, height and RGBA pixels, top row first.
pub fn decode(bmp: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    let u32_at = |at: usize| Some(u32::from_le_bytes(bmp.get(at..at + 4)?.try_into().ok()?));
    if bmp.get(..2)? != b"BM" || u32_at(30)? != 0 {
        return None;
    }
    let data = u32_at(10)? as usize;
    let header = u32_at(14)? as usize;
    let width = i32::from_le_bytes(bmp.get(18..22)?.try_into().ok()?);
    let height = i32::from_le_bytes(bmp.get(22..26)?.try_into().ok()?);
    let bits = u16::from_le_bytes(bmp.get(28..30)?.try_into().ok()?) as usize;
    let (width, bottom_up) = (width.unsigned_abs() as usize, height > 0);
    let height = height.unsigned_abs() as usize;
    if width == 0 || height == 0 || width * height > 64 << 20 || !matches!(bits, 8 | 24 | 32) {
        return None;
    }
    let palette = bmp.get(14 + header..data)?;
    let stride = (width * bits).div_ceil(32) * 4;
    let mut rgba = Vec::with_capacity(width * height * 4);
    for row in 0..height {
        let source = if bottom_up { height - 1 - row } else { row };
        let line = bmp.get(data + source * stride..data + source * stride + stride)?;
        for column in 0..width {
            let [b, g, r] = match bits {
                8 => {
                    let index = *line.get(column)? as usize * 4;
                    [
                        *palette.get(index)?,
                        *palette.get(index + 1)?,
                        *palette.get(index + 2)?,
                    ]
                }
                _ => {
                    let at = column * bits / 8;
                    [line[at], line[at + 1], line[at + 2]]
                }
            };
            rgba.extend([r, g, b, 255]);
        }
    }
    Some((width, height, rgba))
}

/// A PNG, JPEG or BMP file as a 24-bit BMP (the form drawings keep pictures in),
/// at most `max_side` pixels on its longer side. Returns the BMP and its size.
pub fn import_picture(file: &[u8], max_side: u32) -> Result<(Vec<u8>, [u32; 2]), String> {
    let picture = image::load_from_memory(file).map_err(|error| error.to_string())?;
    let picture = if picture.width().max(picture.height()) > max_side {
        picture.thumbnail(max_side, max_side)
    } else {
        picture
    };
    let rgb = picture.to_rgb8();
    let size = [rgb.width(), rgb.height()];
    let mut bmp = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(rgb)
        .write_to(&mut bmp, image::ImageFormat::Bmp)
        .map_err(|error| error.to_string())?;
    Ok((bmp.into_inner(), size))
}

#[cfg(test)]
#[test]
fn decodes_bottom_up_24_bit_pixels() {
    // 2×1 image: blue, red (BGR order, rows padded to 4 bytes).
    let mut bmp = b"BM".to_vec();
    bmp.extend(62u32.to_le_bytes());
    bmp.extend([0; 4]);
    bmp.extend(54u32.to_le_bytes());
    bmp.extend(40u32.to_le_bytes());
    bmp.extend(2i32.to_le_bytes());
    bmp.extend(1i32.to_le_bytes());
    bmp.extend(1u16.to_le_bytes());
    bmp.extend(24u16.to_le_bytes());
    bmp.extend([0; 24]);
    bmp.extend([255, 0, 0, 0, 0, 255, 0, 0]);
    let (width, height, rgba) = decode(&bmp).unwrap();
    assert_eq!((width, height), (2, 1));
    assert_eq!(rgba, [0, 0, 255, 255, 255, 0, 0, 255]);
}

#[cfg(test)]
#[test]
fn imported_png_becomes_a_readable_bmp() {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbImage::from_fn(3, 2, |x, _| image::Rgb([x as u8 * 100, 0, 0]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let (bmp, size) = import_picture(png.get_ref(), 1600).unwrap();
    assert_eq!(size, [3, 2]);
    let (width, height, rgba) = decode(&bmp).unwrap();
    assert_eq!((width, height), (3, 2));
    assert_eq!(&rgba[4..8], &[100, 0, 0, 255]);
}
