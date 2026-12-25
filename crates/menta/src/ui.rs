//! Dibuja el estado de `app.rs`.
//!
//! La letra de la consola de texto solo tiene 256 símbolos: no existen ♥ ni ♪.
//! Aquí se usan nada más que los que sí tiene, y los 16 colores de la terminal,
//! que son los de la paleta activa.
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Cell, Paragraph, Row, Table},
};

use menta_core::session::{LocalState, TABS, Tab};

use crate::app::App;

const MINT: Color = Color::Green;
const DIM: Color = Color::DarkGray;
const LIKE: Color = Color::Red;
const ART: &str = include_str!("../art/calavera.txt");

fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

pub fn draw(frame: &mut Frame, app: &mut App) {
    let [
        header,
        line_1,
        body,
        line_2,
        song,
        progress,
        notice,
        keys_1,
        keys_2,
    ] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(frame.area());

    draw_header(frame, app, header);
    for area in [line_1, line_2] {
        frame.render_widget(Span::from("─".repeat(area.width.into())).fg(DIM), area);
    }
    draw_body(frame, app, body);
    draw_song(frame, app, song);
    draw_progress(frame, app, progress);
    draw_notice(frame, app, notice);
    draw_keys(frame, app, keys_1, keys_2);
}

fn draw_header(frame: &mut Frame, app: &mut App, area: Rect) {
    let logo = " MENTA ";
    frame.render_widget(logo.fg(Color::Black).bg(MINT).bold(), area);
    let mut x = area.x + logo.len() as u16 + 1;
    for (i, (tab, name)) in TABS.iter().enumerate() {
        let count = match tab {
            Tab::Queue if !app.session.queue.is_empty() => {
                format!(" ({})", app.session.queue.len())
            }
            Tab::Likes if !app.session.likes.is_empty() => {
                format!(" ({})", app.session.likes.len())
            }
            _ => String::new(),
        };
        let style = if *tab == app.tab {
            Style::new().fg(MINT).bold()
        } else {
            Style::new()
        };
        let label = Line::from(vec![
            Span::from(format!(" {} ", i + 1)).fg(DIM),
            Span::styled(format!("{name}{count} "), style),
        ]);
        let width = label.width() as u16;
        let spot = Rect { x, width, ..area }.intersection(area);
        frame.render_widget(label, spot);
        app.areas.tabs[i] = spot;
        x += width + 1;
    }
}

fn draw_body(frame: &mut Frame, app: &mut App, area: Rect) {
    let tracks = app.visible();
    if tracks.is_empty() || (app.session.is_searching && app.tab == Tab::Discover) {
        app.areas.rows = Rect::default();
        return draw_empty(frame, app, area);
    }

    let mut state = app.tables[app.tab as usize];
    let playing = app.session.playing().map(|t| t.id.as_str());
    let rows: Vec<Row> = tracks
        .iter()
        .enumerate()
        .map(|(i, t)| {
            // En la cola puede haber repetidas: manda la posición.
            let is_playing = match app.tab {
                Tab::Queue => app.session.current == Some(i),
                _ => playing == Some(t.id.as_str()),
            };
            let plays = if t.is_local() {
                String::new()
            } else {
                t.plays.to_string()
            };
            let length = if t.duration_secs > 0 {
                clock(t.duration_secs)
            } else {
                String::new()
            };
            let row = Row::new([
                Cell::from(if is_playing { "▶" } else { "" }).fg(MINT),
                Cell::from(t.artist.as_str()),
                Cell::from(t.title.as_str()),
                Cell::from(if app.session.liked.contains(&t.id) {
                    "<3"
                } else {
                    ""
                })
                .fg(LIKE),
                Cell::from(Line::from(length).right_aligned()).fg(DIM),
                Cell::from(Line::from(plays).right_aligned()).fg(DIM),
            ]);
            if is_playing { row.fg(MINT) } else { row }
        })
        .collect();

    let header = Row::new([
        Cell::from(""),
        Cell::from("Artista"),
        Cell::from("Canción"),
        Cell::from(""),
        Cell::from(Line::from("Dura").right_aligned()),
        Cell::from(Line::from("Escuchas").right_aligned()),
    ]);
    let table = Table::new(
        rows,
        [
            Constraint::Length(1),
            Constraint::Percentage(30),
            Constraint::Fill(1),
            Constraint::Length(2),
            Constraint::Length(6),
            Constraint::Length(8),
        ],
    )
    .header(header.fg(DIM))
    .row_highlight_style(Style::new().fg(Color::Black).bg(MINT));
    frame.render_stateful_widget(table, area, &mut state);
    *app.table() = state;
    app.areas.rows = Rect {
        y: area.y + 1,
        height: area.height.saturating_sub(1),
        ..area
    };
}

fn draw_empty(frame: &mut Frame, app: &App, area: Rect) {
    let message = match app.tab {
        Tab::Discover if app.session.is_searching => {
            format!("Buscando rarezas de «{}»…", app.session.genre)
        }
        Tab::Discover => "Pulsa / y escribe un género, o c para el Botón del Caos".into(),
        Tab::Queue => "La cola está vacía. Pulsa Intro o a sobre una canción".into(),
        Tab::Likes => "Pulsa m para guardar aquí la canción que suena".into(),
        Tab::Local if app.session.local_state != LocalState::Ready => "Leyendo tu música…".into(),
        Tab::Local if !app.session.library_filter.is_empty() => {
            "Ninguna coincide. Esc quita el filtro".into()
        }
        Tab::Local => "No hay canciones en tu carpeta Música".into(),
    };
    let mut lines = Vec::new();
    // El dibujo solo si cabe entero.
    if app.tab == Tab::Discover && usize::from(area.height) >= ART.lines().count() + 3 {
        let width = ART.lines().map(|l| l.chars().count()).max().unwrap_or(0);
        lines.extend(
            ART.lines()
                .map(|l| Line::from(format!("{l:<width$}")).fg(MINT)),
        );
        lines.push(Line::default());
    }
    lines.push(Line::from(message));
    let height = (lines.len() as u16).min(area.height);
    let centered = Rect {
        y: area.y + (area.height - height) / 2,
        height,
        ..area
    };
    frame.render_widget(Paragraph::new(lines).centered(), centered);
}

fn draw_song(frame: &mut Frame, app: &App, area: Rect) {
    let Some(track) = app.session.playing() else {
        frame.render_widget(" Nada sonando".fg(DIM), area);
        return;
    };
    let mut line = vec![
        Span::from(if app.session.is_paused {
            " Pausa  "
        } else {
            " ▶ "
        })
        .fg(MINT)
        .bold(),
        Span::from(track.title.as_str()).bold(),
    ];
    if !track.artist.is_empty() {
        line.push(Span::from(format!(" — {}", track.artist)));
    }
    if app.session.liked.contains(&track.id) {
        line.push(Span::from("  <3").fg(LIKE));
    }
    frame.render_widget(Line::from(line), area);
}

fn draw_progress(frame: &mut Frame, app: &mut App, area: Rect) {
    let total = if app.session.playing().is_some() {
        app.session.duration as u32
    } else {
        0
    };
    let [now, bar, end, volume] = Layout::horizontal([
        Constraint::Length(8),
        Constraint::Min(1),
        Constraint::Length(8),
        Constraint::Length(10),
    ])
    .areas(area);
    app.areas.progress = if total > 0 { bar } else { Rect::default() };

    let part = if total > 0 {
        (app.session.position / f64::from(total)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let filled = (f64::from(bar.width) * part).round() as usize;
    frame.render_widget(
        Line::from(format!("{} ", clock(app.session.position as u32))).right_aligned(),
        now,
    );
    frame.render_widget(
        Line::from(vec![
            Span::from("█".repeat(filled)).fg(MINT),
            Span::from("░".repeat(usize::from(bar.width) - filled)).fg(DIM),
        ]),
        bar,
    );
    frame.render_widget(format!(" {}", clock(total)), end);
    frame.render_widget(
        Line::from(format!("Vol {:.0} ", app.session.volume))
            .right_aligned()
            .fg(DIM),
        volume,
    );
}

fn draw_notice(frame: &mut Frame, app: &App, area: Rect) {
    let line = match &app.input {
        Some(text) => {
            let label = if app.tab == Tab::Local {
                " Filtrar: "
            } else {
                " Género: "
            };
            let line = Line::from(vec![label.fg(MINT).bold(), Span::from(text.as_str())]);
            let x = area.x + (line.width() as u16).min(area.width.saturating_sub(1));
            frame.set_cursor_position((x, area.y));
            line
        }
        None => Line::from(format!(" {}", app.session.notice)).fg(Color::Yellow),
    };
    frame.render_widget(line, area);
}

fn draw_keys(frame: &mut Frame, app: &App, first: Rect, second: Rect) {
    let extra: &[(&str, &str)] = match app.tab {
        Tab::Queue => &[("x", "quitar")],
        _ => &[("a", "encolar")],
    };
    let slash = if app.tab == Tab::Local {
        "filtrar"
    } else {
        "género"
    };
    let top = [("/", slash), ("c", "caos"), ("Intro", "tocar")];
    let bottom = [
        ("m", "<3 la que suena"),
        ("M", "<3 la marcada"),
        ("← →", "10 s"),
        ("+ -", "volumen"),
        ("Tab", "sección"),
        ("q", "salir"),
    ];
    let controls = [
        ("Espacio", "pausa"),
        ("n p", "cambiar"),
        (
            "r",
            if app.session.is_shuffled {
                "azar sí"
            } else {
                "azar no"
            },
        ),
    ];
    let render = |keys: Vec<&(&'static str, &'static str)>| {
        let spans = keys.into_iter().flat_map(|(key, what)| {
            [
                Span::from(format!(" {key}")).fg(MINT),
                Span::from(format!(" {what} ")).fg(DIM),
            ]
        });
        Line::from_iter(spans)
    };
    frame.render_widget(
        render(top.iter().chain(extra).chain(&controls).collect()),
        first,
    );
    frame.render_widget(render(bottom.iter().collect()), second);
}

#[cfg(test)]
mod tests {
    use ratatui::{Terminal, backend::TestBackend};

    use super::*;
    use crate::app::tests::{app, track};

    fn screen(app: &mut App, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal.draw(|frame| draw(frame, app)).unwrap();
        let buffer = terminal.backend().buffer();
        buffer
            .content()
            .chunks(width.into())
            .map(|row| row.iter().map(|c| c.symbol()).collect::<String>() + "\n")
            .collect()
    }

    /// Símbolos que no son ASCII ni latín y sí están en Lat15-Fixed16.
    const CONSOLE: &str = "▶█░─—…←→";

    #[test]
    fn only_uses_symbols_the_text_console_has() {
        let mut app = app();
        app.session.discover = vec![track("a", "A")];
        app.session.queue = vec![track("a", "A")];
        app.session.liked.insert("a".into());
        app.session.current = Some(0);
        app.session.position = 100.0;
        for (tab, _) in TABS {
            app.tab = tab;
            for searching in [false, true] {
                app.session.is_searching = searching;
                for c in screen(&mut app, 120, 50).chars() {
                    assert!(
                        (c as u32) < 0x100 || CONSOLE.contains(c),
                        "falta «{c}» en la consola"
                    );
                }
            }
        }
    }

    #[test]
    fn everything_fits_in_80_columns() {
        let mut app = app();
        app.session.discover = vec![track("a", "Una canción")];
        app.session.queue = vec![track("a", "Una canción")];
        app.session.current = Some(0);
        let screen = screen(&mut app, 80, 24);
        for text in [
            "Mi música",
            "Una canción",
            "3:20",
            "cambiar",
            "salir",
            "Escuchas",
        ] {
            assert!(screen.contains(text), "no se ve «{text}»:\n{screen}");
        }
    }

    #[test]
    fn survives_a_tiny_window() {
        let mut app = app();
        app.session.discover = vec![track("a", "A")];
        for (width, height) in [(1, 1), (10, 5), (30, 9)] {
            screen(&mut app, width, height);
        }
    }
}
