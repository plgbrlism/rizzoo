use image::DynamicImage;
use image::imageops::FilterType;
use std::path::Path;

use crate::color::extract::ColorExtractor;
use crate::color::types::Rgb;
use crate::config::{Style, ThemeMode};

const THUMBNAIL_SIZE: u32 = 128;

fn colorfulness(image: &DynamicImage) -> f64 {
    let rgb = image.to_rgb8();
    let mut rg_sum = 0.0;
    let mut yb_sum = 0.0;
    let mut rg_sq_sum = 0.0;
    let mut yb_sq_sum = 0.0;
    let mut count = 0u64;

    for pixel in rgb.pixels() {
        let r = pixel[0] as f64;
        let g = pixel[1] as f64;
        let b = pixel[2] as f64;
        let rg = (r - g).abs();
        let yb = (0.5 * (r + g) - b).abs();
        rg_sum += rg;
        yb_sum += yb;
        rg_sq_sum += rg * rg;
        yb_sq_sum += yb * yb;
        count += 1;
    }

    if count == 0 {
        return 0.0;
    }

    let mean_rg = rg_sum / count as f64;
    let mean_yb = yb_sum / count as f64;
    let var_rg = (rg_sq_sum / count as f64 - mean_rg * mean_rg).max(0.0);
    let var_yb = (yb_sq_sum / count as f64 - mean_yb * mean_yb).max(0.0);
    (var_rg + var_yb).sqrt() + 0.3 * (mean_rg * mean_rg + mean_yb * mean_yb).sqrt()
}

pub fn detect_mode_from_image(image: &DynamicImage) -> ThemeMode {
    let resized = image.resize_exact(1, 1, FilterType::Lanczos3);
    let pixel = resized.to_rgb8();
    let pixel = pixel.get_pixel(0, 0);
    let tone = Rgb::rgb(pixel[0], pixel[1], pixel[2]).to_hct().tone();
    if tone > 60.0 {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    }
}

pub fn detect_variant_from_image(image: &DynamicImage) -> Style {
    let thumb = image.thumbnail(THUMBNAIL_SIZE, THUMBNAIL_SIZE);
    let score = colorfulness(&thumb);
    if score < 6.0 {
        Style::Monochrome
    } else if score < 20.0 {
        Style::Neutral
    } else if score < 70.0 {
        Style::TonalSpot
    } else {
        Style::Vibrant
    }
}

pub fn detect_mode(path: &Path) -> Option<ThemeMode> {
    let image = ColorExtractor::open(path).ok()?;
    Some(detect_mode_from_image(&image))
}

pub fn detect_variant(path: &Path) -> Option<Style> {
    let image = ColorExtractor::open(path).ok()?;
    Some(detect_variant_from_image(&image))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb as ImageRgb, RgbImage};

    fn solid(color: [u8; 3]) -> DynamicImage {
        DynamicImage::ImageRgb8(RgbImage::from_pixel(32, 32, ImageRgb(color)))
    }

    #[test]
    fn grayscale_is_monochrome() {
        assert_eq!(
            detect_variant_from_image(&solid([128, 128, 128])),
            Style::Monochrome
        );
    }

    #[test]
    fn colorful_gradient_is_vibrant() {
        let mut image = RgbImage::new(32, 32);
        for (x, y, pixel) in image.enumerate_pixels_mut() {
            *pixel = ImageRgb([
                ((x * 7) % 256) as u8,
                ((y * 5) % 256) as u8,
                (((x + y) * 3) % 256) as u8,
            ]);
        }
        assert_eq!(
            detect_variant_from_image(&DynamicImage::ImageRgb8(image)),
            Style::Vibrant
        );
    }

    #[test]
    fn dark_and_light_mode_detection() {
        assert_eq!(
            detect_mode_from_image(&solid([20, 20, 30])),
            ThemeMode::Dark
        );
        assert_eq!(
            detect_mode_from_image(&solid([240, 240, 250])),
            ThemeMode::Light
        );
    }
}
