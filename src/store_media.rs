//! Preserve the Store notice even when an upload is separated from its folder.
use std::{io, path::Path};
use tiny_skia::Pixmap;

pub const NOTICE: &str = include_str!("../packaging/COPYRIGHT.txt");
pub const COPYRIGHT: &str = "Copyright (c) 2026 Matt Pyne. All rights reserved. TinyARCADE Store media excluded from the software GPL.";

pub fn prepare(dir: &Path) -> io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join("COPYRIGHT.txt"), NOTICE)
}

pub fn png(image: &Pixmap) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    // Insert a Latin-1 tEXt chunk before IEND, preserving the original pixel stream.
    let mut png = image.encode_png()?;
    let end = png.split_off(png.len() - 12);
    let text = format!("Copyright\0{COPYRIGHT}");
    png.extend_from_slice(&(text.len() as u32).to_be_bytes());
    let start = png.len();
    png.extend_from_slice(b"tEXt");
    png.extend_from_slice(text.as_bytes());
    png.extend_from_slice(&crc32fast::hash(&png[start..]).to_be_bytes());
    png.extend_from_slice(&end);
    Ok(png)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn notice_survives_png_export_without_changing_pixels() {
        let mut image = Pixmap::new(2, 2).unwrap();
        image.fill(tiny_skia::Color::WHITE);
        let bytes = png(&image).unwrap();
        assert!(
            bytes
                .windows(COPYRIGHT.len())
                .any(|s| s == COPYRIGHT.as_bytes())
        );
        assert_eq!(Pixmap::decode_png(&bytes).unwrap().data(), image.data());
    }
}
