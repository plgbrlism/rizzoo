use clap::{Parser, Subcommand};
use std::path::PathBuf;

use crate::color::types::Rgb;
use crate::config::{Contrast, JsonFormat, PreferMode, PreviewMode, Style, ThemeMode};

#[derive(Parser, Debug, Clone)]
#[command(
    name = "rizzoo",
    version = env!("CARGO_PKG_VERSION"),
    about = "cross-platform Material 3 color generation with templates",
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    #[arg(
        short = 'i',
        long = "image",
        value_name = "PATH",
        value_hint = clap::ValueHint::AnyPath,
        conflicts_with = "image_url",
        help = "image file / directory as the color source"
    )]
    pub image: Option<PathBuf>,

    #[arg(
        short = 'u', long = "image-url", value_name = "URL",
        value_hint = clap::ValueHint::Url,
        conflicts_with_all = ["image", "reload_scheme"],
        help = "url of an image to use as the color source"
    )]
    pub image_url: Option<String>,

    #[arg(
        short = 'c', long = "color", value_name = "COLOR",
        conflicts_with_all = ["image", "image_url", "reload_scheme"],
        help = "CSS color (#rgb, #rrggbb, rgb(), hsl()) as the color source"
    )]
    pub color: Option<String>,

    #[arg(
        short = 'P', long = "pick", value_name = "N",
        value_parser = clap::value_parser!(u8).range(0..5),
        conflicts_with = "prefer",
        help = "explicitly choose the most optimal source color 0-4"
    )]
    pub pick: Option<u8>,

    #[arg(
        short = 'e',
        long = "prefer",
        value_name = "MODE",
        conflicts_with = "pick",
        help = "auto-pick the source color by darkness, lightness, or saturation"
    )]
    pub prefer: Option<PreferMode>,

    #[arg(
        long = "open-picker",
        default_value_t = false,
        conflicts_with = "pick",
        help = "open the interactive color picker"
    )]
    pub open_picker: bool,

    #[arg(
        short = 'r',
        long = "render",
        default_value_t = false,
        help = "fill template files with colors"
    )]
    pub render: bool,

    #[arg(
        short = 'o',
        long = "output",
        default_value_t = false,
        help = "write all processed templates to output"
    )]
    pub output: bool,

    #[arg(
        long = "output-only",
        value_name = "APP",
        help = "write specific processed template to output"
    )]
    pub output_to: Option<String>,

    #[arg(
        short = 'p',
        long = "preview",
        value_name = "VARIANT",
        num_args = 0..=1,
        default_missing_value = "dark",
        help = "print palette table"
    )]
    pub preview: Option<PreviewMode>,

    #[arg(
        long = "json",
        value_name = "FORMAT",
        num_args = 0..=1,
        default_missing_value = "hex",
        help = "print palette as JSON (hex, strip, rgb, rgba, hsl, hsla)"
    )]
    pub json: Option<JsonFormat>,

    #[arg(
        long = "show-source-colors",
        default_value_t = false,
        help = "print extracted source colors and exit"
    )]
    pub show_source_colors: bool,

    #[arg(
        long = "continue-on-error",
        default_value_t = false,
        help = "continue rendering other templates when one fails"
    )]
    pub continue_on_error: bool,

    #[arg(
        short = 'n',
        long = "dry-run",
        default_value_t = false,
        help = "skip writing outputs, colors.json, hooks, and wallpaper"
    )]
    pub dry_run: bool,

    #[arg(
        short = 'm',
        long = "mode",
        value_name = "VARIANT",
        help = "theme variant for template rendering (dark, light, smart)"
    )]
    pub mode: Option<ThemeMode>,

    #[arg(
        short = 'q',
        long = "silent",
        default_value_t = false,
        help = "suppress process outputs"
    )]
    pub silent: bool,

    #[arg(
        short = 'v',
        long = "verbose",
        default_value_t = false,
        help = "show progress output"
    )]
    pub verbose: bool,

    #[arg(
        short = 'd',
        long = "debug",
        default_value_t = false,
        help = "show debug output"
    )]
    pub debug: bool,

    #[arg(
        short = 'S',
        long = "style",
        value_name = "STYLE",
        default_value = "tonal-spot",
        help = "choose a Material 3 style"
    )]
    pub style: Style,

    #[arg(
        short = 't',
        long = "contrast",
        value_name = "LEVEL",
        default_value = "standard",
        help = "choose color contrast levels"
    )]
    pub contrast: Contrast,

    #[arg(
        short = 'b',
        long = "blend-style",
        value_name = "STYLE",
        help = "blend with a second Material 3 style"
    )]
    pub blend_style: Option<Style>,

    #[arg(
        long = "blend-ratio",
        value_name = "RATIO",
        default_value_t = 0.5,
        help = "blend ratio 0.1 – 0.9 (requires --blend-style)"
    )]
    pub blend_ratio: f64,

    #[arg(
        short = 'w',
        long = "wallpaper",
        default_value_t = false,
        help = "set as desktop wallpaper"
    )]
    pub wallpaper: bool,

    #[arg(
        short = 'R',
        long = "reload-scheme",
        default_value_t = false,
        conflicts_with_all = ["image", "image_url"],
        help = "reload last generated color scheme"
    )]
    pub reload_scheme: bool,

    #[arg(
        short = 'W',
        long = "watch",
        default_value_t = false,
        help = "watch relevant files and re-render on change"
    )]
    pub watch: bool,

    #[arg(
        long = "init",
        default_value_t = false,
        help = "generate a default configuration file ( warns if already existing )"
    )]
    pub init: bool,

    #[arg(
        long = "init-overwrite",
        default_value_t = false,
        conflicts_with = "init",
        help = "overwrite configuration file with defaults"
    )]
    pub init_overwrite: bool,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Command {
    /// Generate shell completion scripts
    Completions {
        /// Shell to generate completions for
        shell: CompletionShell,
        /// Write UTF-8 completion script to a file instead of stdout
        #[arg(long, value_name = "FILE", value_hint = clap::ValueHint::FilePath)]
        out: Option<PathBuf>,
    },
}

#[derive(clap::ValueEnum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionShell {
    Bash,
    Zsh,
    Fish,
    #[value(name = "powershell", alias = "pwsh")]
    PowerShell,
    Elvish,
    Nushell,
}

impl Cli {
    /// The mode templates render with, after precedence: CLI flag overrides
    /// config default (both applied in `Configuration::merge`), falling back
    /// to Dark so behavior is unchanged for users who never set a mode.
    pub fn resolved_mode(&self) -> ThemeMode {
        self.mode.unwrap_or_default()
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.command.is_some() || self.init || self.init_overwrite {
            return Ok(());
        }
        let has_image = self.image.is_some() || self.image_url.is_some();
        if !has_image
            && self.color.is_none()
            && !self.reload_scheme
            && !self.output
            && self.output_to.is_none()
            && !self.render
            && self.preview.is_none()
            && self.json.is_none()
            && !self.show_source_colors
            && !self.open_picker
        {
            return Err(
                "what to do?\n [-i image, -u url, -c color, -R reload-scheme, -r render, -o output, --output-only APP, -p preview, --json, --show-source-colors, --open-picker]".into()
            );
        }
        if self.prefer.is_some() && !has_image {
            return Err("--prefer needs an image (-i or -u)".into());
        }
        if let Some(ref color) = self.color
            && Rgb::parse(color).is_none()
        {
            return Err(format!("invalid color '{color}'"));
        }
        if self.blend_ratio < 0.1 || self.blend_ratio > 0.9 {
            return Err("--blend-ratio must be between 0.1 and 0.9".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    fn parse(args: &[&str]) -> Cli {
        let mut all = vec!["rizzoo"];
        all.extend_from_slice(args);
        Cli::parse_from(all)
    }

    fn valid(args: &[&str]) -> bool {
        parse(args).validate().is_ok()
    }

    #[test]
    fn init_alone_is_valid() {
        assert!(valid(&["--init"]));
    }

    #[test]
    fn init_overwrite_alone_is_valid() {
        assert!(valid(&["--init-overwrite"]));
    }

    #[test]
    fn init_conflicts_with_init_overwrite() {
        assert!(Cli::try_parse_from(["rizzoo", "--init", "--init-overwrite"]).is_err());
    }

    #[test]
    fn empty_invocation_errors() {
        assert!(!valid(&[]));
    }

    #[test]
    fn action_flags_alone_are_valid() {
        // re-process the cached colors.json: each of these alone is a legit command
        assert!(valid(&["--preview"]));
        assert!(valid(&["--render"]));
        assert!(valid(&["--output"]));
        assert!(valid(&["--output-only", "alacritty"]));
        assert!(valid(&["--open-picker"]));
    }

    #[test]
    fn preview_with_source_is_valid() {
        assert!(valid(&["-p", "-c", "#ff0000"]));
    }

    #[test]
    fn invalid_hex_color_errors() {
        assert!(!valid(&["-c", "not-a-hex"]));
        assert!(valid(&["-c", "#ff0000"]));
    }

    #[test]
    fn prefer_requires_image() {
        assert!(!valid(&["-e", "darkness"]));
        assert!(valid(&["-e", "darkness", "-i", "img.png"]));
    }

    #[test]
    fn blend_ratio_out_of_bounds() {
        let mut c = parse(&["-c", "#ffffff", "-b", "vibrant"]);
        c.blend_ratio = 1.5;
        assert!(c.validate().is_err());
        c.blend_ratio = -0.1;
        assert!(c.validate().is_err());
        c.blend_ratio = 0.05;
        assert!(c.validate().is_err(), "below minimum 0.10 must error");
        c.blend_ratio = 0.995;
        assert!(c.validate().is_err(), "above maximum 0.99 must error");
        c.blend_ratio = 0.5;
        assert!(c.validate().is_ok());
    }

    #[test]
    fn pick_range_enforced_by_clap() {
        assert!(Cli::try_parse_from(["rizzoo", "-p", "-c", "#fff", "-P", "99"]).is_err());
        assert!(Cli::try_parse_from(["rizzoo", "-p", "-c", "#fff", "-P", "3"]).is_ok());
    }

    #[test]
    fn image_conflicts_with_image_url() {
        assert!(Cli::try_parse_from(["rizzoo", "-i", "a.png", "-u", "http://x/y.png"]).is_err());
    }

    #[test]
    fn reload_scheme_conflicts_with_image() {
        assert!(Cli::try_parse_from(["rizzoo", "-R", "-i", "a.png"]).is_err());
    }

    #[test]
    fn preview_allows_silent() {
        assert!(valid(&["-c", "#ff0000", "-p", "-q"]));
    }

    #[test]
    fn verbose_and_debug_parse() {
        assert!(parse(&["-c", "#ff0000", "-v"]).verbose);
        assert!(parse(&["-c", "#ff0000", "-d"]).debug);
    }

    #[test]
    fn completions_parse_without_source() {
        assert!(Cli::try_parse_from(["rizzoo", "completions", "bash"]).is_ok());
        assert!(Cli::try_parse_from(["rizzoo", "completions", "zsh"]).is_ok());
        assert!(Cli::try_parse_from(["rizzoo", "completions", "powershell"]).is_ok());
        assert!(Cli::try_parse_from(["rizzoo", "completions", "pwsh"]).is_ok());
        assert!(Cli::try_parse_from(["rizzoo", "completions", "nushell"]).is_ok());
        assert!(Cli::try_parse_from(["rizzoo", "completions", "nope"]).is_err());
        let cli = parse(&["completions", "fish"]);
        assert!(cli.validate().is_ok());
    }

    #[test]
    fn color_accepts_css_forms() {
        assert!(valid(&["-c", "#fff", "-p"]));
        assert!(valid(&["-c", "rgb(255, 0, 0)", "-p"]));
        assert!(valid(&["-c", "hsl(120, 100%, 50%)", "-p"]));
        assert!(!valid(&["-c", "#12", "-p"]));
    }

    #[test]
    fn json_and_source_colors_are_actions() {
        assert!(valid(&["-c", "#ff0000", "--json"]));
        assert!(valid(&["-i", "wall.png", "--json", "rgb"]));
        assert!(valid(&["-i", "wall.png", "--show-source-colors"]));
        assert!(valid(&["-c", "#ff0000", "--continue-on-error"]));
    }
}
