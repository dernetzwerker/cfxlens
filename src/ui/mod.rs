//! Presentation helpers shared by all views.

pub mod flags;
mod flags_index;
pub mod theme;
pub mod widgets;

use eframe::egui;

/// `1234567` → `1,234,567` (separator depends on the language).
pub fn fmt_num(n: i64, sep: char) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(sep);
        }
        out.push(ch);
    }
    if n < 0 { format!("-{out}") } else { out }
}

/// `2026-12-18T10:05:00.000Z` → `2026-12-18 10:05 UTC`
pub fn short_date(iso: &str) -> String {
    let ok = iso.len() >= 16 && iso.is_char_boundary(16) && iso.as_bytes()[10] == b'T';
    if ok { format!("{} {} UTC", &iso[..10], &iso[11..16]) } else { iso.to_string() }
}

/// Decodes PNG/JPEG/WebP/GIF with strict limits and scales it down to at most `max` px.
pub fn decode_image(bytes: &[u8], max: u32) -> Result<egui::ColorImage, String> {
    let format = image::guess_format(bytes).map_err(|_| "not an image (unknown format)".to_string())?;
    if !matches!(format, image::ImageFormat::Png | image::ImageFormat::Jpeg | image::ImageFormat::WebP | image::ImageFormat::Gif)
    {
        return Err(format!("unsupported image format {format:?}"));
    }
    let mut reader = image::ImageReader::with_format(std::io::Cursor::new(bytes), format);
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    limits.max_alloc = Some(64 * 1024 * 1024);
    reader.limits(limits);
    let mut img = reader.decode().map_err(|e| format!("invalid image: {e}"))?.to_rgba8();
    if img.width() > max || img.height() > max {
        img = image::DynamicImage::ImageRgba8(img).resize(max, max, image::imageops::FilterType::Triangle).to_rgba8();
    }
    let size = [img.width() as usize, img.height() as usize];
    Ok(egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatting() {
        assert_eq!(fmt_num(1_234_567, '.'), "1.234.567");
        assert_eq!(fmt_num(-1200, ','), "-1,200");
        assert_eq!(fmt_num(12, ','), "12");
        assert_eq!(short_date("2026-12-18T10:05:00.000Z"), "2026-12-18 10:05 UTC");
        assert_eq!(short_date("broken"), "broken");
    }

    #[test]
    fn image_decoding() {
        assert!(decode_image(b"<html>blocked</html>", 64).is_err());
        for format in [image::ImageFormat::Png, image::ImageFormat::Jpeg, image::ImageFormat::WebP, image::ImageFormat::Gif] {
            let mut buf = Vec::new();
            let img = image::DynamicImage::ImageRgb8(image::RgbImage::new(200, 100));
            img.write_to(&mut std::io::Cursor::new(&mut buf), format).unwrap();
            assert_eq!(decode_image(&buf, 64).unwrap().resolution(), [64, 32], "{format:?}");
        }
        // Cfx serves logos as lossy (VP8) WebP, 96x96.
        let lossy = include_bytes!("testdata/logo-lossy.webp");
        assert_eq!(&lossy[12..16], b"VP8 ");
        assert_eq!(decode_image(lossy, 64).unwrap().resolution(), [64, 64]);
    }
}
