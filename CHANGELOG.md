# Changelog

## 0.8.2 - 2026-12-28

### Fixed
- Pass Windows hook scripts to `cmd /C` without losing quotes/spaces.
- Make hook tests portable by using native PowerShell/cmd file creation instead of POSIX redirection.

## 0.8.1 - 2026-12-28

### Fixed
- Link `user32` on Windows so `SystemParametersInfoW` resolves in native MSVC builds and releases.

## 0.8.0 - 2026-12-28

### Added
- Shell completions for Bash, Zsh, Fish, PowerShell, Elvish, and Nushell via `rizzoo completions <shell> [--out FILE]`.
- `--json [FORMAT]` output (`hex`, `strip`, `rgb`, `rgba`, `hsl`, `hsla`).
- `--show-source-colors` to print extracted source colors and exit.
- Smart mode (`-m smart`) and smart palette style (`-S smart`) based on image analysis.
- CSS color input for `--color` and `[custom_colors]`: `#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, `rgb()`, `rgba()`, `hsl()`, `hsla()`.
- `--continue-on-error` and `continue_on_error` config option for template rendering.
- Release workflow builds platform archives with binary plus generated completions.
- CI runs formatting, clippy, native Linux/macOS/Windows tests, and Rust 1.88 MSRV check.

### Changed
- Project description corrected: Material 3 color generation, not the full Material 3 Expressive design system.
- Docs now list accurate platform config/cache paths and supported image formats.
- Hooks and wallpaper commands use `cmd /C` on Windows and `sh -c` elsewhere.
- Template rendering aggregates per-template errors and continues rendering other templates.
- Repository layout/docs synced across README and wiki; Matugen migration guide added.

### Fixed
- AVIF URL downloads now use the `.avif` cache extension and are reused.
- Missing-template error message no longer points to a misspelled config directory.
- Template parse errors are reported with filename and source location.
- Stale Troubleshooting entries removed.

## 0.7.5 and earlier

See git history and previous release notes.
