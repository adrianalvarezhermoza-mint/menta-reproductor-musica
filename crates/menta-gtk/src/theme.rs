//! Estilo de la ventana y sus temas, los mismos de Menta 0.7.1.
use std::{fs, path::PathBuf};

use gtk::{CssProvider, gdk, gio, glib, pango, prelude::*};

const FONT: &[u8] = include_bytes!("../assets/Righteous-Regular.ttf");

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Base {
    Light,
    Dark,
    Mid,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Theme {
    Mint,
    Dark,
    Neon,
    /// Un tono al azar (0-359) en claro, oscuro o medio.
    Surprise(u32, Base),
    /// Los colores del escritorio: `~/.config/menta/colores.css`.
    System,
}

/// El verde neón de las capturas de la 0.7.1.
pub const DEFAULT: Theme = Theme::Surprise(113, Base::Dark);

impl Theme {
    pub fn parse(text: &str) -> Option<Theme> {
        Some(match text.split(':').collect::<Vec<_>>()[..] {
            ["menta"] => Theme::Mint,
            ["oscuro"] => Theme::Dark,
            ["neon"] => Theme::Neon,
            ["sistema"] => Theme::System,
            ["sorpresa", hue, base] => Theme::Surprise(
                hue.parse::<u32>().ok()? % 360,
                match base {
                    "claro" => Base::Light,
                    "medio" => Base::Mid,
                    _ => Base::Dark,
                },
            ),
            _ => return None,
        })
    }

    pub fn name(self) -> String {
        match self {
            Theme::Mint => "menta".into(),
            Theme::Dark => "oscuro".into(),
            Theme::Neon => "neon".into(),
            Theme::System => "sistema".into(),
            Theme::Surprise(hue, base) => {
                let base = match base {
                    Base::Light => "claro",
                    Base::Dark => "oscuro",
                    Base::Mid => "medio",
                };
                format!("sorpresa:{hue}:{base}")
            }
        }
    }

    /// La sorpresa conserva el tipo del tema en el que estabas.
    pub fn base(self) -> Base {
        match self {
            Theme::Mint => Base::Light,
            Theme::Neon => Base::Mid,
            Theme::Surprise(_, base) => base,
            Theme::Dark | Theme::System => Base::Dark,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Theme::Mint => "Claro Menta",
            Theme::Dark => "Oscuro Premium",
            Theme::Neon => "Neón Medio",
            Theme::System => "Como el escritorio",
            Theme::Surprise(_, Base::Light) => "Sorpresa clara",
            Theme::Surprise(_, Base::Dark) => "Sorpresa oscura",
            Theme::Surprise(_, Base::Mid) => "Sorpresa media",
        }
    }

    fn css(self, cover: Option<[u8; 3]>, is_solid: bool) -> String {
        let mut v: Vec<(&str, String)> = Vec::new();
        let mut set = |pairs: &[(&'static str, &str)]| {
            v.extend(pairs.iter().map(|(name, value)| (*name, value.to_string())));
        };
        const LIGHT: [(&str, &str); 9] = [
            ("fg", "#1f2937"),
            ("fg-soft", "#374151"),
            ("on-accent", "#ffffff"),
            ("danger", "#be123c"),
            ("panel", "rgb(255 255 255 / 0.4)"),
            ("panel-border", "rgb(255 255 255 / 0.7)"),
            ("surface", "#fbfffe"),
            ("line", "rgb(31 41 55 / 0.09)"),
            ("glow-mix", "38%"),
        ];
        match self {
            Theme::Mint => {
                set(&LIGHT);
                set(&[
                    ("fg-muted", "#556070"),
                    ("accent", "#047857"),
                    ("accent-soft", "#a7f3d0"),
                    ("accent-wash", "#d1fae5"),
                    ("canvas", "#e6fffa"),
                    ("bg-a", "rgb(167 243 208 / 0.75)"),
                    ("bg-b", "rgb(153 246 228 / 0.6)"),
                    ("root-bg", "rgb(230 255 250 / 0.9)"),
                ]);
            }
            Theme::Dark => set(&[
                ("fg", "#ecfdf5"),
                ("fg-soft", "#b4c2bc"),
                ("fg-muted", "#8a9a94"),
                ("accent", "#a7f3d0"),
                ("accent-soft", "#1f4d3d"),
                ("accent-wash", "#19211e"),
                ("on-accent", "#0a0e0d"),
                ("canvas", "#0a0e0d"),
                ("danger", "#fda4af"),
                ("panel", "rgb(0 0 0 / 0.4)"),
                ("panel-border", "rgb(255 255 255 / 0.06)"),
                ("surface", "#111715"),
                ("line", "rgb(255 255 255 / 0.08)"),
                ("bg-a", "rgb(167 243 208 / 0.10)"),
                ("bg-b", "rgb(110 231 183 / 0.07)"),
                ("root-bg", "rgb(10 14 13 / 0.94)"),
                ("glow-mix", "38%"),
            ]),
            Theme::Neon => set(&[
                ("fg", "#f1f5f9"),
                ("fg-soft", "#dbe3ec"),
                ("fg-muted", "#c3cfdd"),
                ("accent", "#2fdcf3"),
                ("accent-soft", "#0e7490"),
                ("accent-wash", "#24384a"),
                ("on-accent", "#04121c"),
                ("canvas", "#2f4458"),
                ("danger", "#fda4af"),
                ("panel", "rgb(148 163 184 / 0.16)"),
                ("panel-border", "rgb(148 163 184 / 0.22)"),
                ("surface", "#243546"),
                ("line", "rgb(241 245 249 / 0.1)"),
                ("bg-a", "rgb(14 165 233 / 0.35)"),
                ("bg-b", "rgb(6 182 212 / 0.28)"),
                ("root-bg", "rgb(47 68 88 / 0.94)"),
                ("glow-mix", "38%"),
            ]),
            Theme::System => set(&[
                ("fg", "@texto"),
                ("fg-soft", "mix(@texto, @tenue, 0.35)"),
                ("fg-muted", "mix(@texto, @tenue, 0.7)"),
                ("accent", "@acento"),
                ("accent-soft", "mix(@base, @acento, 0.3)"),
                ("accent-wash", "@panel"),
                ("on-accent", "@base"),
                ("canvas", "@base"),
                ("danger", "@rojo"),
                ("panel", "alpha(@panel, 0.45)"),
                ("panel-border", "alpha(@borde, 0.8)"),
                ("surface", "@panel"),
                ("line", "alpha(@texto, 0.1)"),
                ("bg-a", "alpha(@acento, 0.12)"),
                ("bg-b", "alpha(@acento2, 0.1)"),
                ("root-bg", "alpha(@base, 0.94)"),
                ("glow-mix", "38%"),
            ]),
            Theme::Surprise(h, base) => {
                let c = |s: u32, l: u32| format!("hsl({h} {s}% {l}%)");
                let a = |hue: u32, s: u32, l: u32, alpha: f32| {
                    format!("hsl({} {s}% {l}% / {alpha})", hue % 360)
                };
                let mut own = |pairs: Vec<(&'static str, String)>| v.extend(pairs);
                match base {
                    Base::Light => {
                        own(LIGHT
                            .map(|(name, value)| (name, value.to_string()))
                            .to_vec());
                        own(vec![
                            ("fg-muted", c(14, 35)),
                            ("accent", c(70, 27)),
                            ("accent-soft", c(75, 82)),
                            ("accent-wash", c(80, 91)),
                            ("canvas", c(90, 96)),
                            ("bg-a", a(h, 80, 82, 0.8)),
                            ("bg-b", a(h + 40, 80, 85, 0.6)),
                            ("root-bg", a(h, 90, 96, 0.9)),
                            ("glow-mix", "58%".into()),
                            ("glow", a(h + 180, 85, 62, 1.0)),
                        ]);
                    }
                    Base::Dark => own(vec![
                        ("fg", c(30, 95)),
                        ("fg-soft", c(15, 80)),
                        ("fg-muted", c(12, 64)),
                        ("accent", c(95, 70)),
                        ("accent-soft", c(55, 24)),
                        ("accent-wash", c(35, 13)),
                        ("on-accent", c(40, 7)),
                        ("canvas", c(40, 6)),
                        ("danger", "#fda4af".into()),
                        ("panel", "rgb(0 0 0 / 0.45)".into()),
                        ("panel-border", a(h, 90, 70, 0.10)),
                        ("surface", c(35, 9)),
                        ("line", "rgb(255 255 255 / 0.08)".into()),
                        ("bg-a", a(h, 95, 55, 0.16)),
                        ("bg-b", a(h + 60, 95, 55, 0.11)),
                        ("root-bg", a(h, 40, 6, 0.95)),
                        ("glow-mix", "55%".into()),
                        ("glow", a(h + 60, 100, 60, 1.0)),
                    ]),
                    Base::Mid => own(vec![
                        ("fg", c(30, 96)),
                        ("fg-soft", c(20, 89)),
                        ("fg-muted", c(18, 84)),
                        // Los azules y violetas necesitan más luz para leerse.
                        (
                            "accent",
                            c(90, if (200..320).contains(&h) { 80 } else { 68 }),
                        ),
                        ("accent-soft", c(70, 30)),
                        ("accent-wash", c(26, 20)),
                        ("on-accent", c(50, 8)),
                        ("canvas", c(28, 24)),
                        ("danger", "#fda4af".into()),
                        ("panel", a(h, 20, 70, 0.16)),
                        ("panel-border", a(h, 20, 70, 0.22)),
                        ("surface", c(28, 18)),
                        ("line", "rgb(255 255 255 / 0.1)".into()),
                        ("bg-a", a(h, 95, 55, 0.32)),
                        ("bg-b", a(h + 50, 95, 55, 0.24)),
                        ("root-bg", a(h, 28, 24, 0.95)),
                        ("glow-mix", "55%".into()),
                        ("glow", a(h + 50, 100, 62, 1.0)),
                    ]),
                }
            }
        }
        // Sin transparencia: colores planos sacados del propio tema.
        if is_solid {
            let mix = |part| format!("color-mix(in srgb, var(--fg) {part}%, var(--canvas))");
            v.retain(|(name, _)| !SOLID.contains(name));
            v.extend([
                ("panel", mix(5)),
                ("panel-border", mix(10)),
                ("surface", mix(3)),
                ("bg-a", "transparent".into()),
                ("bg-b", "transparent".into()),
                ("root-bg", "var(--canvas)".into()),
            ]);
        }
        // Salvo la sorpresa, el resplandor toma el color de la carátula.
        if !v.iter().any(|(name, _)| *name == "glow") {
            let [r, g, b] = cover.unwrap_or([167, 243, 208]);
            v.push(("glow", format!("rgb({r} {g} {b})")));
        }
        let vars: String = v
            .iter()
            .map(|(name, value)| format!("--{name}: {value};\n"))
            .collect();
        format!(":root {{\n{vars}}}\n")
    }
}

/// Lo que cambia al quitar la transparencia.
const SOLID: [&str; 6] = [
    "panel",
    "panel-border",
    "surface",
    "bg-a",
    "bg-b",
    "root-bg",
];

pub struct Style {
    vars: CssProvider,
}

impl Style {
    pub fn install() -> Style {
        load_font();
        let display = gdk::Display::default().expect("GTK ya está en marcha");
        let add = |provider: &CssProvider, priority| {
            gtk::style_context_add_provider_for_display(&display, provider, priority);
        };
        // El parpadeo es una animación: con el buscador abierto gastaba un 40 % de CPU.
        gtk::Settings::for_display(&display).set_gtk_cursor_blink(false);
        let style = CssProvider::new();
        style.load_from_string(include_str!("style.css"));
        add(&style, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        watch_system_colors(&add);
        let vars = CssProvider::new();
        add(&vars, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 2);
        Style { vars }
    }

    /// `cover` es el color de la carátula que suena, para el resplandor.
    pub fn apply(&self, theme: Theme, cover: Option<[u8; 3]>, is_solid: bool) {
        self.vars.load_from_string(&theme.css(cover, is_solid));
    }
}

/// Los colores del escritorio cambian sin reiniciar la ventana.
fn watch_system_colors(add: &dyn Fn(&CssProvider, u32)) {
    let colors = CssProvider::new();
    let file = gio::File::for_path(glib::user_config_dir().join("menta/colores.css"));
    let load = {
        let (colors, file) = (colors.clone(), file.clone());
        move || match file.load_contents(gio::Cancellable::NONE) {
            Ok((css, _)) => colors.load_from_bytes(&glib::Bytes::from_owned(css)),
            Err(_) => colors.load_from_string(""),
        }
    };
    load();
    add(&colors, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1);
    if let Ok(monitor) = file.monitor_file(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE) {
        monitor.connect_changed(move |_, _, _, event| {
            if event == gio::FileMonitorEvent::ChangesDoneHint {
                load();
            }
        });
        // Vigila mientras viva el programa.
        std::mem::forget(monitor);
    }
}

/// Righteous va dentro del programa, pero Pango solo lee letras de un archivo.
fn load_font() {
    let path: PathBuf = glib::user_cache_dir().join("menta/Righteous-Regular.ttf");
    if fs::metadata(&path).map_or(0, |m| m.len()) != FONT.len() as u64 {
        let _ = path.parent().map(fs::create_dir_all);
        let _ = fs::write(&path, FONT);
    }
    // Sin ella se usa otra redondeada: no es para dejar de abrir la ventana.
    let _ = pangocairo_font_map().add_font_file(&path);
}

fn pangocairo_font_map() -> pango::FontMap {
    gtk::Label::new(None)
        .pango_context()
        .font_map()
        .expect("GTK siempre tiene letras")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn themes_survive_being_saved() {
        for theme in [
            Theme::Mint,
            Theme::Dark,
            Theme::Neon,
            Theme::System,
            DEFAULT,
            Theme::Surprise(7, Base::Light),
            Theme::Surprise(200, Base::Mid),
        ] {
            assert_eq!(Theme::parse(&theme.name()), Some(theme));
        }
        assert_eq!(Theme::parse("otro"), None);
    }

    #[test]
    fn every_theme_defines_the_same_colors() {
        let names = |t: Theme| {
            let css = t.css(None, false);
            let mut names: Vec<String> = css
                .lines()
                .filter_map(|l| {
                    l.strip_prefix("--")?
                        .split_once(':')
                        .map(|(n, _)| n.to_string())
                })
                .collect();
            names.sort();
            names.dedup();
            names
        };
        let all = names(Theme::Dark);
        for theme in [
            Theme::Mint,
            Theme::Neon,
            Theme::System,
            DEFAULT,
            Theme::Surprise(7, Base::Light),
            Theme::Surprise(200, Base::Mid),
        ] {
            assert_eq!(names(theme), all, "{theme:?}");
        }
    }
}
