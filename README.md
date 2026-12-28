<div align="center">
  <img src="https://raw.githubusercontent.com/plgbrlism/rizzoo/master/assets/ukiir.svg"
   width=25%
   height=25%>
   <br><br>
  <img src="https://raw.githubusercontent.com/plgbrlism/rizzoo/master/assets/rizzoo.svg"
   width=25%
   height=25%>
   <br><br>
  cross-platform Material 3 color generation for your desktop
  <br>
  <sub>(pronounced: rihz-oo)</sub>
  <br><br>
  <img alt="license" src="https://custom-icon-badges.demolab.com/github/license/plgbrlism/rizzoo?color=6b21a8&labelColor=523f62&style=for-the-badge&logo=law&logoColor=white">
  <a href="https://crates.io/crates/rizzoo">
    <img alt="version" src="https://img.shields.io/crates/v/rizzoo?color=6b21a8&labelColor=523f62&style=for-the-badge&logo=rust&logoColor=white&cache=1">
  </a>
  <img alt="stars" src="https://img.shields.io/github/stars/plgbrlism/rizzoo?color=6b21a8&labelColor=523f62&style=for-the-badge&logo=github&logoColor=white&cache=1">
  <br><br>
  <a href="#showcase">Showcase</a>
  |
  <a href="#installation">Installation</a>
  |
  <a href="https://github.com/plgbrlism/rizzoo/wiki">Wiki</a>
  |
  <a href="#acknowledgements">Acknowledgements</a>
</div>

## Features

- **Material 3 dynamic color** — accessible light and dark color roles from any image, URL, or hex/CSS color.
- **Nine palette styles** — `tonal-spot`, `neutral`, `vibrant`, `expressive`, `rainbow`, `fruit-salad`, `monochrome`, `fidelity`, `content`, plus `smart` image-based detection.
- **Source color picking** — choose a candidate (`-P`, `-e`, `--open-picker`), or inspect candidates with `--show-source-colors`.
- **Scheme blending** — mix two palette styles at a custom ratio.
- **Smart mode** — `--mode smart` picks light or dark from the image; `--style smart` picks a fitting palette style.
- **Color filters** — 21 filters such as `hex_raw`, `rgb`, `hsl`, `lighten`, `darken`, `blend`, `harmonize`, and `ensure_contrast`, chainable with `:`.
- **Templates & configuration** — output paths, post hooks, conditional templates, and options in `config.toml`.
- **Scriptable output** — `--json` prints the generated palette in `hex`, `strip`, `rgb`, `rgba`, `hsl`, or `hsla` formats.
- **Shell completions** — Bash, Zsh, Fish, PowerShell, Elvish, and Nushell.
- **Wallpaper wrappers** — Windows, macOS, X11, and Wayland.
- **Caching & live reload** — identical images reuse cache; `-W` watches templates and config.

`rizzoo` generates **color roles and templates only**. It does not implement the broader Material 3 Expressive design system (motion, shapes, typography, components).

## Showcase

![WebP Showcase](assets/showcase.webp)
![GIF Showcase](assets/showcase.gif)

## Usage

```sh
# from an image
rizzoo -i ~/Pictures/wall.jpg -r -o -p

# from a hex or CSS color
rizzoo -c "#7c3aed" -r -o
rizzoo -c "hsl(262, 80%, 48%)" -r -o

# from a URL
rizzoo -u "https://example.com/wall.jpg" -r -o

# print JSON for scripts
rizzoo -i ~/Pictures/wall.jpg --json
rizzoo -c "#7c3aed" --json rgb

# first run? generate a config file
rizzoo --init
```

`-r` renders templates to cache, `-o` writes them to their configured output paths, and `-p` previews the palette. A plain run prints nothing — add `-v` for progress and `-d` for debug detail.

Full flag list in the [CLI Reference](https://github.com/plgbrlism/rizzoo/wiki/CLI-Usage).

## Installation

Prebuilt archives are attached to [GitHub releases](https://github.com/plgbrlism/rizzoo/releases) for Linux x86_64, macOS (x86_64 and Apple Silicon), and Windows x86_64. Each archive includes the binary and generated shell completions.

```sh
cargo install rizzoo
```

From source instead (Rust 1.88+):

```sh
git clone https://github.com/plgbrlism/rizzoo && cd rizzoo
cargo build --release
sudo ./install.sh
```

## Shell completions

```sh
# Bash
rizzoo completions bash --out ~/.local/share/bash-completion/completions/rizzoo

# Zsh
rizzoo completions zsh --out ~/.zfunc/_rizzoo

# Fish
rizzoo completions fish --out ~/.config/fish/completions/rizzoo.fish

# PowerShell / Elvish / Nushell
rizzoo completions powershell --out ./rizzoo.ps1
rizzoo completions elvish --out ~/.config/elvish/lib/rizzoo.elv
rizzoo completions nushell --out ~/.config/nushell/completions/rizzoo.nu
```

See [Completions](https://github.com/plgbrlism/rizzoo/wiki/Completions) for profile setup on Linux, macOS, and Windows.

## Configuration

`rizzoo` reads `config.toml` from its platform config directory:

| OS | Config path | Cache path |
|---|---|---|
| Linux | `$XDG_CONFIG_HOME/rizzoo/config.toml` (default `~/.config/rizzoo/config.toml`) | `$XDG_CACHE_HOME/rizzoo` (default `~/.cache/rizzoo`) |
| macOS | `~/Library/Application Support/com.rizzoo.rizzoo/config.toml` | `~/Library/Caches/com.rizzoo.rizzoo` |
| Windows | `%APPDATA%\rizzoo\rizzoo\config\config.toml` | `%LOCALAPPDATA%\rizzoo\rizzoo\cache` |

`rizzoo --init` writes a default config to the platform location.

```toml
style = "tonal-spot"
mode  = "dark"
# continue_on_error = true

[wallpaper]
set     = false
command = "swaybg -i {{ image }} -m fill"

[alacritty]
template  = "colors-alacritty.toml"
output    = "~/.config/alacritty/colors.toml"
post_hook = "pkill -SIGUSR1 alacritty"
```

`post_hook` is spawned in the background after the template is written; rizzoo does not wait for it to finish, so slow scripts never delay the run. Hook stderr stays attached to the terminal, but note there is no post-exit guarantee that a hook's side effects are complete. Add `enabled = false` to skip an entry. Full schema in [Configuration](https://github.com/plgbrlism/rizzoo/wiki/Configuration).

## Templates

Templates live in the config directory's `templates/` folder (for example `~/.config/rizzoo/templates/` on Linux). Every Material role is a hex string:

```css
:root {
  --md-sys-color-primary: {{ primary }};
  --md-sys-color-surface: {{ surface }};
  --md-sys-color-error:   {{ error }};
}
```

Filter and chain with `:`:

```css
--border: {{ outline:darken(0.1):rgba(0.5) }};
```

Syntax and variables in the [Template Guide](https://github.com/plgbrlism/rizzoo/wiki/Templating); all 21 filters in the [Filter Reference](https://github.com/plgbrlism/rizzoo/wiki/Filters). Coming from Matugen? See [Migrating from Matugen](https://github.com/plgbrlism/rizzoo/wiki/Migrating-from-Matugen).

## Acknowledgements

- [matugen](https://github.com/InioX/matugen) - material theming inspiration
- [pywal](https://github.com/dylanaraps/pywal) - popularized wallpaper-based color theming
- [mcu-material-color](https://crates.io/crates/mcu-material-color) - rust port of google material color utilities
- [wallust](https://codeberg.org/explosion-mental/wallust.git)
- [hellwal](https://github.com/danihek/hellwal)
- [cwal](https://github.com/nitinbhat972/cwal)

## License

[MIT](LICENSE.md)
