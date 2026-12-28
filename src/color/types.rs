use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Copy)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl std::fmt::Display for Rgb {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "#{:02x}{:02x}{:02x}", self.r, self.g, self.b) // todo: impl altered Rgb variants
    }
}

impl Rgb {
    #[allow(clippy::self_named_constructors)]
    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub fn to_hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    pub fn to_raw_hex(&self) -> String {
        format!("{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.trim().trim_start_matches('#');
        let pair = |s: &str| u8::from_str_radix(s, 16).ok();
        let (r, g, b) = match hex.len() {
            3 | 4 => {
                let nibble = |idx: usize| {
                    let c = hex.as_bytes()[idx];
                    let digit = (c as char).to_digit(16)? as u8;
                    Some(digit * 17)
                };
                (nibble(0)?, nibble(1)?, nibble(2)?)
            }
            6 | 8 => (pair(&hex[0..2])?, pair(&hex[2..4])?, pair(&hex[4..6])?),
            _ => return None,
        };
        Some(Self { r, g, b })
    }

    /// Parse CSS color forms used by CLI/config custom colors.
    /// Accepts `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`, `rgba()`,
    /// `hsl()`, `hsla()`. Alpha channels are ignored because `Rgb` is opaque.
    pub fn parse(input: &str) -> Option<Self> {
        let input = input.trim();
        if input.is_empty() {
            return None;
        }
        if !input.contains('(') {
            return Self::from_hex(input);
        }
        let open = input.find('(')?;
        let func = input[..open].trim().to_ascii_lowercase();
        let close = input.rfind(')')?;
        if close <= open {
            return None;
        }
        let inner = input[open + 1..close].trim();
        let color_part = inner.split('/').next()?.trim();
        let args: Vec<&str> = if color_part.contains(',') {
            color_part.split(',').map(str::trim).collect()
        } else {
            color_part.split_whitespace().collect()
        };
        if args.len() < 3 {
            return None;
        }
        match func.as_str() {
            "rgb" | "rgba" => {
                let channel = |s: &str| -> Option<u8> {
                    if let Some(pct) = s.strip_suffix('%') {
                        let v: f64 = pct.trim().parse().ok()?;
                        Some((v * 2.55).round().clamp(0.0, 255.0) as u8)
                    } else {
                        let v: f64 = s.parse().ok()?;
                        Some(v.round().clamp(0.0, 255.0) as u8)
                    }
                };
                Some(Self {
                    r: channel(args[0])?,
                    g: channel(args[1])?,
                    b: channel(args[2])?,
                })
            }
            "hsl" | "hsla" => {
                let hue: f64 = args[0].trim_end_matches("deg").trim().parse().ok()?;
                let percent = |s: &str| -> Option<f64> {
                    s.trim()
                        .trim_end_matches('%')
                        .trim()
                        .parse::<f64>()
                        .ok()
                        .map(|v| v.clamp(0.0, 100.0))
                };
                let sat = percent(args[1])?;
                let light = percent(args[2])?;
                Some(Self::from_hsl_tuple(hue.rem_euclid(360.0), sat, light))
            }
            _ => None,
        }
    }

    pub fn to_css_rgb(&self) -> String {
        format!("rgb({}, {}, {})", self.r, self.g, self.b)
    }

    pub fn to_css_rgba(&self, alpha: &str) -> String {
        format!("rgba({}, {}, {}, {})", self.r, self.g, self.b, alpha)
    }

    pub fn to_argb_u32(&self) -> u32 {
        (255u32 << 24) | ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    pub fn from_argb_u32(argb: u32) -> Self {
        Self {
            r: ((argb >> 16) & 0xFF) as u8,
            g: ((argb >> 8) & 0xFF) as u8,
            b: (argb & 0xFF) as u8,
        }
    }

    pub fn to_hsl(&self) -> String {
        let (h, s, l) = self.to_tuple_hsl();
        format!("hsl({:.0}, {:.0}%, {:.0}%)", h, s, l)
    }

    pub fn to_hsla(&self, alpha: &str) -> String {
        let (h, s, l) = self.to_tuple_hsl();
        format!("hsla({:.0}, {:.0}%, {:.0}%, {})", h, s, l, alpha)
    }

    // ~~ Color Space ~~
    pub fn to_hct(&self) -> mcu_material_color::hct::Hct {
        mcu_material_color::hct::Hct::from_int(self.to_argb_u32())
    }

    // sRGB → HSL conversion. Returns (hue 0-360, saturation 0-100, lightness 0-100).
    // Lightness uses the (max+min)/2 convention (not HSL's usual formula which
    // produces a different L for the same perceptual brightness). The saturation
    // formula accounts for the lightness axis to avoid dividing by zero at the
    // extremes (delta=0 → hue=0, saturation=0).
    pub fn to_tuple_hsl(&self) -> (f64, f64, f64) {
        let r = self.r as f64 / 255.0;
        let g = self.g as f64 / 255.0;
        let b = self.b as f64 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let l = (max + min) / 2.0;
        if delta == 0.0 {
            return (0.0, 0.0, l * 100.0);
        }
        let s = delta / (1.0 - (2.0 * l - 1.0).abs());
        let h = if max == r {
            60.0 * (((g - b) / delta).rem_euclid(6.0))
        } else if max == g {
            60.0 * (((b - r) / delta) + 2.0)
        } else {
            60.0 * (((r - g) / delta) + 4.0)
        };
        (
            h.clamp(0.0, 360.0),
            (s * 100.0).clamp(0.0, 100.0),
            (l * 100.0).clamp(0.0, 100.0),
        )
    }

    // HSL → sRGB conversion. Inverse of to_hsl_tuple.
    // Uses the standard HSL algorithm with hue_to_Rgb helper that maps hue
    // sextants to RGB channels. Achromatic case (s=0) is handled separately
    // to avoid division by zero in the saturation formula.
    pub fn from_hsl_tuple(h: f64, s: f64, l: f64) -> Self {
        let s = s / 100.0;
        let l = l / 100.0;
        if s == 0.0 {
            let v = (l * 255.0).round().clamp(0.0, 255.0) as u8;
            return Self { r: v, g: v, b: v };
        }
        let hue_to_rgb = |p: f64, q: f64, mut t: f64| -> f64 {
            if t < 0.0 {
                t += 1.0;
            }
            if t > 1.0 {
                t -= 1.0;
            }
            if t < 1.0 / 6.0 {
                return p + (q - p) * 6.0 * t;
            }
            if t < 1.0 / 2.0 {
                return q;
            }
            if t < 2.0 / 3.0 {
                return p + (q - p) * (2.0 / 3.0 - t) * 6.0;
            }
            p
        };
        let q = if l < 0.5 {
            l * (1.0 + s)
        } else {
            l + s - l * s
        };
        let p = 2.0 * l - q;
        let h = h / 360.0;
        Self {
            r: (hue_to_rgb(p, q, h + 1.0 / 3.0) * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8,
            g: (hue_to_rgb(p, q, h) * 255.0).round().clamp(0.0, 255.0) as u8,
            b: (hue_to_rgb(p, q, h - 1.0 / 3.0) * 255.0)
                .round()
                .clamp(0.0, 255.0) as u8,
        }
    }

    pub fn saturation(&self) -> f32 {
        self.to_tuple_hsl().1 as f32 / 100.0
    }

    // Relative luminance per WCAG: sRGB linearization + Rec.709 weights.
    // The piecewise function undoes the sRGB gamma curve to get linear
    // light values, then weights by human cone sensitivity (red 21%,
    // green 72%, blue 7%). The 0.03928 threshold is the sRGB spec's
    // breakpoint between linear and gamma-encoded segments.
    pub fn luminance_wcag(&self) -> f32 {
        fn adjust_wcag(c: u8) -> f32 {
            let sc = c as f32 / 255.0;
            if sc <= 0.03928 {
                sc / 12.92
            } else {
                ((sc + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * adjust_wcag(self.r) + 0.7152 * adjust_wcag(self.g) + 0.0722 * adjust_wcag(self.b)
    }
}

impl Serialize for Rgb {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Rgb {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Rgb::from_hex(&s).ok_or_else(|| serde::de::Error::custom("invalid hex"))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MaterialRoles {
    pub primary: Rgb,
    pub on_primary: Rgb,
    pub primary_container: Rgb,
    pub on_primary_container: Rgb,
    pub primary_fixed: Rgb,
    pub primary_fixed_dim: Rgb,
    pub on_primary_fixed: Rgb,
    pub on_primary_fixed_variant: Rgb,
    pub secondary: Rgb,
    pub on_secondary: Rgb,
    pub secondary_container: Rgb,
    pub on_secondary_container: Rgb,
    pub secondary_fixed: Rgb,
    pub secondary_fixed_dim: Rgb,
    pub on_secondary_fixed: Rgb,
    pub on_secondary_fixed_variant: Rgb,
    pub tertiary: Rgb,
    pub on_tertiary: Rgb,
    pub tertiary_container: Rgb,
    pub on_tertiary_container: Rgb,
    pub tertiary_fixed: Rgb,
    pub tertiary_fixed_dim: Rgb,
    pub on_tertiary_fixed: Rgb,
    pub on_tertiary_fixed_variant: Rgb,
    pub error: Rgb,
    pub on_error: Rgb,
    pub error_container: Rgb,
    pub on_error_container: Rgb,
    pub error_fixed: Rgb,
    pub error_fixed_dim: Rgb,
    pub on_error_fixed: Rgb,
    pub on_error_fixed_variant: Rgb,
    pub surface: Rgb,
    pub on_surface: Rgb,
    pub surface_container: Rgb,
    pub surface_container_low: Rgb,
    pub surface_container_high: Rgb,
    pub surface_container_highest: Rgb,
    pub surface_bright: Rgb,
    pub surface_dim: Rgb,
    pub on_surface_variant: Rgb,
    pub surface_tint: Rgb,
    pub surface_container_lowest: Rgb,
    pub outline: Rgb,
    pub outline_variant: Rgb,
    pub inverse_surface: Rgb,
    pub inverse_on_surface: Rgb,
    pub inverse_primary: Rgb,
    pub background: Rgb,
    pub on_background: Rgb,
    pub shadow: Rgb,
    pub scrim: Rgb,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DualRoles {
    pub light: MaterialRoles,
    pub dark: MaterialRoles,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct ColorScheme {
    pub wallpaper: String,
    pub roles: DualRoles,
    pub seed_colors: Option<Vec<Rgb>>,
    #[serde(default)]
    pub pick: Option<usize>,
    #[serde(default)]
    pub custom_colors: HashMap<String, String>,
}

impl std::fmt::Debug for ColorScheme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ColorScheme")
            .field("wallpaper", &self.wallpaper)
            .field("roles", &self.roles)
            .field("seed_colors", &self.seed_colors)
            .field("custom_colors", &self.custom_colors)
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full_roles_json() -> String {
        // every MaterialRoles field, serialized via the real generator
        let scheme = crate::color::scheme::SchemeGenerator::generate(
            &Rgb::rgb(75, 32, 130),
            crate::config::Style::TonalSpot,
            0.0,
        );
        let mut json = serde_json::to_string(&scheme).unwrap();
        // drop the custom_colors key to simulate an old cache file
        json = json.replace(",\"custom_colors\":{}", "");
        json
    }

    #[test]
    fn colorscheme_roundtrip_with_custom_colors() {
        let mut json = full_roles_json();
        json = json.replace(
            ",\"seed_colors\":null",
            ",\"seed_colors\":null,\"custom_colors\":{\"accent\":\"#e06c75\"}",
        );
        let cs: ColorScheme = serde_json::from_str(&json).unwrap();
        assert_eq!(cs.custom_colors["accent"], "#e06c75");
        // re-serialize keeps custom_colors
        let again = serde_json::to_string(&cs).unwrap();
        assert!(again.contains("\"custom_colors\""));
    }

    #[test]
    fn colorscheme_old_cache_without_custom_colors_loads() {
        let json = full_roles_json();
        assert!(!json.contains("custom_colors"));
        let cs: ColorScheme = serde_json::from_str(&json).unwrap();
        assert!(cs.custom_colors.is_empty());
        assert_ne!(cs.roles.dark.primary.to_hex(), "");
    }

    #[test]
    fn parse_css_colors() {
        let red = Rgb::rgb(255, 0, 0);
        assert_eq!(Rgb::parse("#f00"), Some(red));
        assert_eq!(Rgb::parse("#ff0000"), Some(red));
        assert_eq!(Rgb::parse("#ff0000ff"), Some(red));
        assert_eq!(Rgb::parse("rgb(255, 0, 0)"), Some(red));
        assert_eq!(Rgb::parse("rgba(255 0 0 / 50%)"), Some(red));
        assert_eq!(Rgb::parse("hsl(0, 100%, 50%)"), Some(red));
        assert_eq!(Rgb::parse("hsl(120 100% 50%)"), Some(Rgb::rgb(0, 255, 0)));
        assert_eq!(Rgb::parse("#xyz"), None);
        assert_eq!(Rgb::parse("rgb(1, 2)"), None);
        assert_eq!(Rgb::parse("not-a-color"), None);
    }
}
