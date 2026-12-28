use serde_json::{Map, Value};

use crate::color::types::{ColorScheme, MaterialRoles, Rgb};
use crate::config::JsonFormat;
use crate::error::LRatio;
use crate::paths::Paths;

pub fn write(paths: &Paths, scheme: &ColorScheme) -> Result<(), LRatio> {
    let json = serde_json::to_string_pretty(scheme)
        .map_err(|e| LRatio::ColorsJsonWrite(paths.output.clone(), e.to_string()))?;
    std::fs::write(&paths.output, json)
        .map_err(|e| LRatio::ColorsJsonWrite(paths.output.clone(), e.to_string()))?;
    Ok(())
}

pub fn read(paths: &Paths) -> Result<ColorScheme, LRatio> {
    let contents = std::fs::read_to_string(&paths.output)
        .map_err(|e| LRatio::CacheRead(paths.output.clone(), e.to_string()))?;
    serde_json::from_str(&contents).map_err(|_| LRatio::CacheCorrupted(paths.output.clone()))
}

pub fn format_color(color: &Rgb, format: JsonFormat) -> String {
    match format {
        JsonFormat::Hex => color.to_hex(),
        JsonFormat::Strip => color.to_raw_hex(),
        JsonFormat::Rgb => color.to_css_rgb(),
        JsonFormat::Rgba => color.to_css_rgba("1.0"),
        JsonFormat::Hsl => color.to_hsl(),
        JsonFormat::Hsla => color.to_hsla("1.0"),
    }
}

fn format_roles(roles: &MaterialRoles, format: JsonFormat) -> Result<Value, LRatio> {
    let value = serde_json::to_value(roles)
        .map_err(|e| LRatio::Custom(format!("failed to serialize roles: {e}")))?;
    let object = value
        .as_object()
        .ok_or_else(|| LRatio::Custom("roles did not serialize to object".into()))?;
    let mut out = Map::new();
    for (name, value) in object {
        let formatted = value
            .as_str()
            .and_then(Rgb::from_hex)
            .map(|color| format_color(&color, format))
            .unwrap_or_else(|| value.to_string());
        out.insert(name.clone(), Value::String(formatted));
    }
    Ok(Value::Object(out))
}

/// Build the `--json` output. Keeps the `colors.json` top-level shape and
/// formats role, custom, and seed colors in the requested CSS/JSON format.
pub fn formatted(
    scheme: &ColorScheme,
    format: JsonFormat,
    seeds: &[Rgb],
    pick: usize,
) -> Result<String, LRatio> {
    let mut root = Map::new();
    root.insert("wallpaper".into(), Value::String(scheme.wallpaper.clone()));
    root.insert("pick".into(), Value::from(pick));
    root.insert(
        "seed_colors".into(),
        Value::Array(
            seeds
                .iter()
                .map(|color| Value::String(format_color(color, format)))
                .collect(),
        ),
    );
    root.insert(
        "roles".into(),
        serde_json::json!({
            "dark": format_roles(&scheme.roles.dark, format)?,
            "light": format_roles(&scheme.roles.light, format)?,
        }),
    );
    let mut custom = Map::new();
    for (name, hex) in &scheme.custom_colors {
        let formatted = Rgb::from_hex(hex)
            .map(|color| format_color(&color, format))
            .unwrap_or_else(|| hex.clone());
        custom.insert(name.clone(), Value::String(formatted));
    }
    root.insert("custom_colors".into(), Value::Object(custom));
    serde_json::to_string_pretty(&Value::Object(root))
        .map_err(|e| LRatio::Custom(format!("failed to serialize JSON output: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::scheme::SchemeGenerator;
    use crate::config::Style;

    #[test]
    fn formatted_json_uses_requested_format() {
        let scheme = SchemeGenerator::generate(&Rgb::rgb(255, 0, 0), Style::TonalSpot, 0.0);
        let raw = formatted(&scheme, JsonFormat::Strip, &[Rgb::rgb(255, 0, 0)], 0).unwrap();
        let value: Value = serde_json::from_str(&raw).unwrap();
        let primary = value["roles"]["dark"]["primary"].as_str().unwrap();
        assert_eq!(primary.len(), 6);
        assert_eq!(value["seed_colors"][0].as_str().unwrap().len(), 6);
        assert!(value["roles"]["light"]["primary"].is_string());
    }

    #[test]
    fn formatted_json_default_hex() {
        let scheme = SchemeGenerator::generate(&Rgb::rgb(255, 0, 0), Style::TonalSpot, 0.0);
        let raw = formatted(&scheme, JsonFormat::Hex, &[], 0).unwrap();
        let value: Value = serde_json::from_str(&raw).unwrap();
        assert!(
            value["roles"]["dark"]["primary"]
                .as_str()
                .unwrap()
                .starts_with('#')
        );
    }
}
