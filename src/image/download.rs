use crate::error::LRatio;
use crate::paths::Paths;
use sha2::{Digest, Sha256};
use std::path::PathBuf;

pub fn download(url: &str) -> Result<PathBuf, LRatio> {
    let mut response = ureq::get(url)
        .call()
        .map_err(|e| LRatio::Custom(format!("failed to download image from URL: {e}")))?;

    let image_size = response
        .body_mut()
        .with_config()
        .limit(1024 * 1024 * 100)
        .read_to_vec()
        .map_err(|e| LRatio::Custom(format!("failed to read image data: {e}")))?;

    if image_size.is_empty() {
        return Err(LRatio::Custom("downloaded image is empty".into()));
    }

    let ext = guess_extension(&image_size);
    let hash = url_hash(url);
    let paths = Paths::resolve()?;
    let path = paths.downloads_dir.join(format!("{}{}", hash, ext));
    std::fs::write(&path, &image_size)
        .map_err(|e| LRatio::Custom(format!("failed to write image file: {e}")))?;
    Ok(path)
}

pub fn url_hash(url: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(url.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect()
}

const DOWNLOAD_EXTENSIONS: [&str; 9] = [
    ".png", ".jpg", ".jpeg", ".webp", ".gif", ".bmp", ".tif", ".tiff", ".avif",
];

pub fn cached_url_path(url: &str, paths: &Paths) -> Option<PathBuf> {
    let hash = url_hash(url);
    for ext in DOWNLOAD_EXTENSIONS {
        let p = paths.downloads_dir.join(format!("{}{}", hash, ext));
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn guess_extension(bytes: &[u8]) -> &'static str {
    if bytes.len() < 4 {
        return ".png";
    }
    match &bytes[..4] {
        [0x89, 0x50, 0x4E, 0x47] => ".png",
        [0xFF, 0xD8, 0xFF, _] => ".jpg",
        [0x52, 0x49, 0x46, 0x46] => ".webp",
        [0x47, 0x49, 0x46, _] => ".gif",
        [0x42, 0x4D, _, _] => ".bmp",
        [0x49, 0x49, 0x2A, 0x00] | [0x4D, 0x4D, 0x00, 0x2A] => ".tif",
        _ if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" => ".avif",
        _ => ".png",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths_in(tmp: &std::path::Path) -> Paths {
        Paths {
            cache_dir: tmp.join("cache"),
            output: tmp.join("cache/colors.json"),
            schemes_dir: tmp.join("cache/schemes"),
            config_dir: tmp.join("config"),
            templates_dir: tmp.join("config/templates"),
            config_toml: tmp.join("config/config.toml"),
            downloads_dir: tmp.join("cache/url-images"),
        }
    }

    #[test]
    fn detects_avif_ftyp_and_tiff_magic() {
        let avif = [0, 0, 0, 24, b'f', b't', b'y', b'p', b'a', b'v', b'i', b'f'];
        assert_eq!(guess_extension(&avif), ".avif");
        assert_eq!(guess_extension(&[0x49, 0x49, 0x2A, 0x00]), ".tif");
        assert_eq!(guess_extension(&[0xFF, 0xD8, 0xFF, 0xE0]), ".jpg");
    }

    #[test]
    fn cached_url_path_finds_avif() {
        let tmp = tempfile::tempdir().unwrap();
        let paths = paths_in(tmp.path());
        std::fs::create_dir_all(&paths.downloads_dir).unwrap();
        let hash = url_hash("https://example.com/a.avif");
        std::fs::write(paths.downloads_dir.join(format!("{hash}.avif")), b"x").unwrap();
        assert_eq!(
            cached_url_path("https://example.com/a.avif", &paths),
            Some(paths.downloads_dir.join(format!("{hash}.avif")))
        );
    }
}
