//! Photographs: files from `content/fotos` are turned upright, resized and stripped of their metadata; everything else
//! is an Unsplash id served by Unsplash.
use image::{DynamicImage, ImageDecoder, ImageReader, codecs::jpeg::JpegEncoder};
use std::{cell::RefCell, collections::HashMap, path::PathBuf};

const WIDTHS: [u32; 4] = [480, 960, 1600, 2400];

pub struct Photo {
    pub src: String,
    pub srcset: String,
    pub size: Option<(u32, u32)>,
}
/// Widths, original size and name of a resized picture.
type Made = (Vec<u32>, (u32, u32), String);
pub struct Photos {
    pub dir: PathBuf,
    pub base: String,
    done: RefCell<HashMap<String, Made>>,
    /// Resized files: (name, bytes).
    pub files: RefCell<Vec<(String, Vec<u8>)>>,
}
impl Photos {
    pub fn new(dir: PathBuf, base: &str) -> Photos {
        Photos { dir, base: base.into(), done: Default::default(), files: Default::default() }
    }
    pub fn get(&self, name: &str) -> Result<Photo, String> {
        if name.starts_with("photo-") && !name.contains('.') {
            let u = |w: u32| format!("https://images.unsplash.com/{name}?auto=format&fit=crop&w={w}&q=75");
            return Ok(Photo { src: u(1600), srcset: WIDTHS.map(|w| format!("{} {w}w", u(w))).join(", "), size: None });
        }
        if name.contains(['/', '\\']) {
            return Err(format!("foto «{name}»: solo el nombre del archivo, sin carpetas"));
        }
        if !self.done.borrow().contains_key(name) {
            let made = self.resize(name).map_err(|e| format!("foto «{name}»: {e}"))?;
            self.done.borrow_mut().insert(name.into(), made);
        }
        let done = self.done.borrow();
        let (widths, size, stem) = &done[name];
        let u = |w: &u32| format!("{}fotos/{stem}-{w}.jpg", self.base);
        let big = widths.iter().rfind(|w| **w <= 1600).unwrap_or(&widths[0]);
        Ok(Photo { src: u(big), srcset: widths.iter().map(|w| format!("{} {w}w", u(w))).collect::<Vec<_>>().join(", "), size: Some(*size) })
    }
    fn resize(&self, name: &str) -> Result<Made, String> {
        let raw = std::fs::read(self.dir.join(name)).map_err(|e| e.to_string())?;
        let mut dec = ImageReader::new(std::io::Cursor::new(&raw)).with_guessed_format().map_err(|e| e.to_string())?.into_decoder().map_err(|e| e.to_string())?;
        let turn = dec.orientation().map_err(|e| e.to_string())?;
        let mut img = DynamicImage::from_decoder(dec).map_err(|e| e.to_string())?;
        img.apply_orientation(turn);
        let img = DynamicImage::ImageRgb8(img.to_rgb8());
        let stem: String = name.rsplit_once('.').map_or(name, |x| x.0).chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
        let stem = format!("{stem}-{}", super::hash(&raw));
        let (w, h) = (img.width(), img.height());
        let mut widths: Vec<u32> = WIDTHS.into_iter().filter(|x| *x < w).collect();
        widths.push(w.min(2400));
        widths.dedup();
        for &x in &widths {
            let small = if x == w { img.clone() } else { img.resize_exact(x, (h * x).div_ceil(w).max(1), image::imageops::FilterType::Lanczos3) };
            let mut out = vec![];
            small.write_with_encoder(JpegEncoder::new_with_quality(&mut out, 80)).map_err(|e| e.to_string())?;
            self.files.borrow_mut().push((format!("fotos/{stem}-{x}.jpg"), out));
        }
        Ok((widths, (w, h), stem))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn own_photos_are_resized_and_anonymous() {
        let d = std::env::temp_dir().join(format!("lopez-fotos-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        // a sideways phone picture: EXIF orientation 6 plus a "secret"
        let img = image::RgbImage::from_fn(1200, 800, |x, _| image::Rgb([if x < 600 { 250 } else { 5 }, 40, 40]));
        let mut j = vec![];
        img.write_with_encoder(JpegEncoder::new(&mut j)).unwrap();
        let mut exif = b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0\x06\0\0\0\0\0\0GPS-SECRET".to_vec();
        let mut seg = vec![0xFF, 0xE1];
        seg.extend(((exif.len() + 2) as u16).to_be_bytes());
        seg.append(&mut exif);
        j.splice(2..2, seg);
        std::fs::write(d.join("Mi Cocina.JPG"), &j).unwrap();
        let p = Photos::new(d.clone(), "/x/");
        let f = p.get("Mi Cocina.JPG").unwrap();
        assert_eq!(f.size, Some((800, 1200)));
        assert!(f.src.starts_with("/x/fotos/mi-cocina-") && f.srcset.contains("480w") && f.srcset.contains("800w") && !f.srcset.contains("960w"));
        let files = p.files.borrow();
        assert_eq!(files.len(), 2);
        assert!(files.iter().all(|x| !x.1.windows(6).any(|w| w == b"SECRET")));
        let i = image::load_from_memory(&files[1].1).unwrap().to_rgb8();
        assert!(i.get_pixel(400, 50)[0] > 200 && i.get_pixel(400, 1150)[0] < 60);
        assert!(p.get("../x.jpg").is_err() && p.get("nada.jpg").is_err());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
