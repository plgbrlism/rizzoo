use std::collections::{BTreeMap, HashMap};

use crate::color::types::{ColorScheme, MaterialRoles, Rgb};
use crate::config::ThemeMode;
use crate::error::LRatio;
use crate::paths::Paths;
use crate::template::interpreter::{TemplateContext, TemplateEvaluator};
use crate::template::parser::TemplateParser;

fn insert_roles(ctx: &mut TemplateContext, roles: &MaterialRoles, suffix: &str) {
    if let Ok(roles_json) = serde_json::to_value(roles)
        && let Some(obj) = roles_json.as_object()
    {
        for (key, value) in obj {
            if let Some(hex) = value.as_str() {
                ctx.vars.insert(format!("{key}{suffix}"), hex.to_string());
            }
        }
    }
}

pub struct TemplateRenderer;

impl TemplateRenderer {
    pub fn render_all(
        paths: &Paths,
        scheme: &ColorScheme,
        custom_colors: Option<&HashMap<String, Rgb>>,
        mode: ThemeMode,
    ) -> Result<(), LRatio> {
        let templates = Self::collect_templates(paths)?;
        let context = Self::build_context(scheme, custom_colors, mode);
        let mut errors = Vec::new();

        for (filename, source) in &templates {
            let nodes = match TemplateParser::parse(source) {
                Ok(nodes) => nodes,
                Err(e) => {
                    errors.push(format!("failed to parse template '{filename}': {e}"));
                    continue;
                }
            };

            let rendered = match TemplateEvaluator::evaluate(&nodes, &context) {
                Ok(rendered) => rendered,
                Err(e) => {
                    errors.push(format!("failed to evaluate template '{filename}': {e}"));
                    continue;
                }
            };

            let out_path = paths.cache_dir.join(filename);

            if out_path.exists()
                && let Ok(existing) = std::fs::read_to_string(&out_path)
                && existing == rendered
            {
                continue;
            }

            let tmp_path = out_path.with_extension("tmp");
            if let Err(e) = std::fs::write(&tmp_path, &rendered) {
                errors.push(LRatio::TemplateWrite(out_path, e.to_string()).to_string());
                continue;
            }
            if let Err(e) = std::fs::rename(&tmp_path, &out_path) {
                errors.push(LRatio::TemplateWrite(out_path, e.to_string()).to_string());
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            Err(LRatio::Custom(errors.join("\n")))
        }
    }

    fn build_context(
        scheme: &ColorScheme,
        custom_colors: Option<&HashMap<String, Rgb>>,
        mode: ThemeMode,
    ) -> TemplateContext {
        let bare_roles = match mode {
            ThemeMode::Dark | ThemeMode::Smart => &scheme.roles.dark,
            ThemeMode::Light => &scheme.roles.light,
        };
        let mut ctx = TemplateContext::new();
        insert_roles(&mut ctx, bare_roles, "");
        insert_roles(&mut ctx, &scheme.roles.dark, "_dark");
        insert_roles(&mut ctx, &scheme.roles.light, "_light");

        ctx.vars
            .insert("wallpaper".into(), scheme.wallpaper.clone());

        // `mode` mirrors the resolved mode; `_light`/`_dark` suffixes stay
        // available regardless of it.
        ctx.vars.insert("mode".into(), mode.as_str().into());

        if let Some(custom) = custom_colors {
            for (name, color) in custom {
                ctx.vars.insert(format!("custom_{}", name), color.to_hex());
            }
        }

        ctx
    }

    fn collect_templates(paths: &Paths) -> Result<BTreeMap<String, String>, LRatio> {
        let mut map = BTreeMap::new();

        if paths.templates_dir.is_dir() {
            let entries = std::fs::read_dir(&paths.templates_dir).map_err(LRatio::Io)?;

            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let filename = match path.file_name().and_then(|n| n.to_str()) {
                    Some(n) => n.to_string(),
                    None => continue,
                };
                match std::fs::read_to_string(&path) {
                    Ok(contents) => {
                        map.insert(filename, contents);
                    }

                    Err(e) => {
                        log::warn!("{}", LRatio::TemplateRead(path, e.to_string()))
                    }
                }
            }
        }

        Ok(map)
    }
}
