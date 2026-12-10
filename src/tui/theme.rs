use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use ratatui::style::Color;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Win98 Light",
            Self::Dark => "Win98 Dark",
        }
    }
}

/// Paleta Neo-Win98 alineada con Win98Classic (Light) y Win98Dark (Dark) de Plasma 6.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Theme {
    pub mode: ThemeMode,
    /// Fondo de ventana / chrome (`#c0c0c0` / `#2b2b2b`).
    pub window_bg: Color,
    /// Superficies secundarias / chrome alterno (`#d4d0c8` / `#363636`).
    pub window_alt: Color,
    /// Fondo de paneles de contenido, listas y gráficos (`#ffffff` / `#1c1c1c`).
    pub view_bg: Color,
    /// Texto principal (`#000000` / `#e6e6e6`).
    pub fg: Color,
    /// Texto secundario / etiquetas / ejes (`#808080` / `#969696`).
    pub muted: Color,
    /// Bordes rectos 3D (`#808080` / `#555555`).
    pub border: Color,
    /// Barra de título activa / selección / tabs activos (`#000080`).
    pub title_bg: Color,
    /// Fin degradado de barra de título / acento secundario (`#1084d0`).
    pub title_bg_end: Color,
    /// Acento retro / métricas secundarias (`#008080` / `#6eb9ff`).
    pub accent_alt: Color,
    /// Texto sobre acento / selección (`#ffffff`).
    pub on_accent: Color,
    /// Estados semánticos de alto contraste.
    pub ok: Color,
    pub warn: Color,
    pub err: Color,
    /// Canales RGB con contraste adaptado al fondo de la vista.
    pub rgb_r: Color,
    pub rgb_g: Color,
    pub rgb_b: Color,
}

impl Theme {
    pub const fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::light(),
            ThemeMode::Dark => Self::dark(),
        }
    }

    pub const fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            window_bg: Color::Rgb(192, 192, 192),    // #c0c0c0
            window_alt: Color::Rgb(212, 208, 200),   // #d4d0c8
            view_bg: Color::Rgb(255, 255, 255),      // #ffffff
            fg: Color::Rgb(0, 0, 0),                 // #000000
            muted: Color::Rgb(128, 128, 128),        // #808080
            border: Color::Rgb(128, 128, 128),       // #808080
            title_bg: Color::Rgb(0, 0, 128),         // #000080
            title_bg_end: Color::Rgb(16, 132, 208),  // #1084d0
            accent_alt: Color::Rgb(0, 128, 128),     // #008080
            on_accent: Color::Rgb(255, 255, 255),    // #ffffff
            ok: Color::Rgb(0, 128, 0),               // #008000
            warn: Color::Rgb(128, 128, 0),           // #808000
            err: Color::Rgb(192, 0, 0),              // #c00000
            rgb_r: Color::Rgb(192, 0, 0),
            rgb_g: Color::Rgb(0, 128, 0),
            rgb_b: Color::Rgb(0, 0, 192),
        }
    }

    pub const fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            window_bg: Color::Rgb(43, 43, 43),       // #2b2b2b
            window_alt: Color::Rgb(54, 54, 54),      // #363636
            view_bg: Color::Rgb(28, 28, 28),         // #1c1c1c
            fg: Color::Rgb(230, 230, 230),           // #e6e6e6
            muted: Color::Rgb(150, 150, 150),        // #969696
            border: Color::Rgb(85, 85, 85),          // #555555
            title_bg: Color::Rgb(0, 0, 128),         // #000080
            title_bg_end: Color::Rgb(16, 132, 208),  // #1084d0
            accent_alt: Color::Rgb(110, 185, 255),   // #6eb9ff
            on_accent: Color::Rgb(255, 255, 255),    // #ffffff
            ok: Color::Rgb(110, 215, 120),           // #6ed778
            warn: Color::Rgb(230, 195, 90),          // #e6c35a
            err: Color::Rgb(255, 110, 110),          // #ff6e6e
            rgb_r: Color::Rgb(255, 110, 110),
            rgb_g: Color::Rgb(110, 215, 120),
            rgb_b: Color::Rgb(110, 185, 255),
        }
    }
}

/// Ruta estándar de `kdeglobals` respetando `XDG_CONFIG_HOME`.
pub fn default_kdeglobals_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("kdeglobals");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".config/kdeglobals")
}

/// Detecta el modo Light/Dark a partir del contenido de `kdeglobals`.
/// Prioriza la luminancia de `[Colors:Window] BackgroundNormal=R,G,B` porque
/// `plasma-apply-lookandfeel` puede omitir `[General] ColorScheme`.
pub fn parse_kdeglobals_mode(content: &str) -> Option<ThemeMode> {
    let mut section = "";
    let mut window_bg_mode: Option<ThemeMode> = None;
    let mut look_and_feel_mode: Option<ThemeMode> = None;
    let mut color_scheme_mode: Option<ThemeMode> = None;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = &line[1..line.len() - 1];
            continue;
        }
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();

        match (section, key) {
            ("Colors:Window", "BackgroundNormal") => {
                if let Some((r, g, b)) = parse_rgb_triplet(val) {
                    let lum = (r as u32 * 299 + g as u32 * 587 + b as u32 * 114) / 1000;
                    window_bg_mode = Some(if lum < 128 { ThemeMode::Dark } else { ThemeMode::Light });
                }
            }
            ("KDE", "LookAndFeelPackage") => {
                look_and_feel_mode = infer_mode_from_name(val);
            }
            ("General", "ColorScheme") => {
                color_scheme_mode = infer_mode_from_name(val);
            }
            _ => {}
        }
    }

    window_bg_mode.or(look_and_feel_mode).or(color_scheme_mode)
}

fn parse_rgb_triplet(s: &str) -> Option<(u8, u8, u8)> {
    let mut parts = s.split(',').map(|p| p.trim().parse::<u8>().ok());
    let r = parts.next()??;
    let g = parts.next()??;
    let b = parts.next()??;
    if parts.next().is_some() {
        return None;
    }
    Some((r, g, b))
}

fn infer_mode_from_name(name: &str) -> Option<ThemeMode> {
    let lower = name.to_ascii_lowercase();
    if lower.contains("dark") {
        Some(ThemeMode::Dark)
    } else if lower.contains("light") || lower.contains("classic") {
        Some(ThemeMode::Light)
    } else {
        None
    }
}

pub fn detect_mode_from_path(path: &Path) -> ThemeMode {
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| parse_kdeglobals_mode(&raw))
        .unwrap_or(ThemeMode::Dark)
}

/// Observa cambios en `kdeglobals` comparando `(mtime, len)` sin dependencias extra.
#[derive(Debug, Clone)]
pub struct ThemeWatcher {
    path: PathBuf,
    stamp: Option<(SystemTime, u64)>,
    mode: ThemeMode,
}

impl ThemeWatcher {
    pub fn new(path: PathBuf) -> Self {
        let stamp = file_stamp(&path);
        let mode = detect_mode_from_path(&path);
        Self { path, stamp, mode }
    }

    pub fn mode(&self) -> ThemeMode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: ThemeMode) {
        self.mode = mode;
    }

    /// Re-lee `kdeglobals` solo si cambió su timestamp o tamaño.
    /// Devuelve `true` si el modo activo cambió.
    pub fn refresh(&mut self) -> bool {
        let next_stamp = file_stamp(&self.path);
        if next_stamp == self.stamp {
            return false;
        }
        self.stamp = next_stamp;
        let next_mode = detect_mode_from_path(&self.path);
        if next_mode != self.mode {
            self.mode = next_mode;
            true
        } else {
            false
        }
    }
}

fn file_stamp(path: &Path) -> Option<(SystemTime, u64)> {
    let meta = fs::metadata(path).ok()?;
    let mtime = meta.modified().ok()?;
    Some((mtime, meta.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sysfs::fake::FakeRoot;

    #[test]
    fn parses_window_background_luminance_for_light_and_dark() {
        let dark_ini = "\
[Colors:Window]
BackgroundNormal=43,43,43
[KDE]
LookAndFeelPackage=org.nixos.neowin98.dark
";
        assert_eq!(parse_kdeglobals_mode(dark_ini), Some(ThemeMode::Dark));

        let light_ini = "\
[Colors:Window]
BackgroundNormal=192,192,192
[KDE]
LookAndFeelPackage=org.nixos.neowin98.light
";
        assert_eq!(parse_kdeglobals_mode(light_ini), Some(ThemeMode::Light));

        // Luminance priority over stale ColorScheme
        let priority_ini = "\
[General]
ColorScheme=Win98Dark
[Colors:Window]
BackgroundNormal=192,192,192
";
        assert_eq!(parse_kdeglobals_mode(priority_ini), Some(ThemeMode::Light));
    }

    #[test]
    fn falls_back_to_look_and_feel_and_color_scheme() {
        let laf_only = "[KDE]\nLookAndFeelPackage=org.nixos.neowin98.light\n";
        assert_eq!(parse_kdeglobals_mode(laf_only), Some(ThemeMode::Light));

        let scheme_only = "[General]\nColorScheme=Win98Classic\n";
        assert_eq!(parse_kdeglobals_mode(scheme_only), Some(ThemeMode::Light));

        let dark_scheme = "[General]\nColorScheme=Win98Dark\n";
        assert_eq!(parse_kdeglobals_mode(dark_scheme), Some(ThemeMode::Dark));

        assert_eq!(parse_kdeglobals_mode("[Colors:Window]\nBackgroundNormal=bad,1,2\n"), None);
    }

    #[test]
    fn watcher_detects_live_light_dark_switch() {
        let r = FakeRoot::new();
        let path = r.path("/kdeglobals");
        fs::write(&path, "[Colors:Window]\nBackgroundNormal=43,43,43\n").unwrap();

        let mut watcher = ThemeWatcher::new(path.clone());
        assert_eq!(watcher.mode(), ThemeMode::Dark);
        assert!(!watcher.refresh());

        // Simular cambio de Plasma a Light (diferente tamaño y/o mtime)
        fs::write(&path, "[Colors:Window]\nBackgroundNormal=192,192,192\n").unwrap();
        assert!(watcher.refresh());
        assert_eq!(watcher.mode(), ThemeMode::Light);
        assert!(!watcher.refresh());

        // Volver a Dark
        fs::write(&path, "[Colors:Window]\nBackgroundNormal=43,43,43\n").unwrap();
        assert!(watcher.refresh());
        assert_eq!(watcher.mode(), ThemeMode::Dark);
    }

    #[test]
    fn missing_kdeglobals_defaults_to_dark() {
        let r = FakeRoot::new();
        let watcher = ThemeWatcher::new(r.path("/nonexistent/kdeglobals"));
        assert_eq!(watcher.mode(), ThemeMode::Dark);
    }
}
