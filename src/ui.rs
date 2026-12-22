use std::io;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Padding, Paragraph, Wrap};
use ratatui::{DefaultTerminal, Frame};

use crate::detect::{System, valid_layout};
use crate::options::{Item, Options, Value};
use crate::theme::{self, Theme};

pub const LOGO: [&str; 2] = [
    "█ █ █▄█ █▀█ █▀█ █▀█ █▀▀ ▄▀█ █▀▄ █▄█",
    "█▀█  █  █▀▀ █▀▄ █▀▄ ██▄ █▀█ █▄▀  █ ",
];

pub struct Summary {
    pub lines: Vec<(String, bool)>,
}

struct App<'a> {
    sys: &'a System,
    opts: &'a mut Options,
    selected: usize,
    review: Option<Summary>,
    scroll: u16,
}

fn color(theme: &Theme, key: &str) -> Color {
    let [r, g, b] = theme.rgb(key);
    Color::Rgb(r, g, b)
}

pub fn choose(
    sys: &System,
    opts: &mut Options,
    summarize: impl Fn(&Options) -> Summary,
) -> io::Result<bool> {
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, App { sys, opts, selected: 0, review: None, scroll: 0 }, summarize);
    ratatui::restore();
    result
}

fn run(
    terminal: &mut DefaultTerminal,
    mut app: App,
    summarize: impl Fn(&Options) -> Summary,
) -> io::Result<bool> {
    loop {
        terminal.draw(|f| draw(f, &app))?;
        let Event::Key(key) = event::read()? else { continue };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return Ok(false);
        }
        if app.review.is_some() {
            match key.code {
                KeyCode::Enter => return Ok(true),
                KeyCode::Esc | KeyCode::Backspace | KeyCode::Left => app.review = None,
                KeyCode::Down => app.scroll = app.scroll.saturating_add(1),
                KeyCode::Up => app.scroll = app.scroll.saturating_sub(1),
                KeyCode::Char('q') => return Ok(false),
                _ => {}
            }
            continue;
        }
        let last = app.opts.0.len() - 1;
        let item = &mut app.opts.0[app.selected];
        match (&mut item.value, key.code) {
            (_, KeyCode::Esc) => return Ok(false),
            (_, KeyCode::Up) => app.selected = app.selected.checked_sub(1).unwrap_or(last),
            (_, KeyCode::Down | KeyCode::Tab) => app.selected = (app.selected + 1) % (last + 1),
            (_, KeyCode::Enter) => {
                let bad = app.opts.0.iter().position(|i| matches!(&i.value, Value::Text(t) if !valid_layout(t)));
                match bad {
                    Some(i) => app.selected = i,
                    None => {
                        app.scroll = 0;
                        app.review = Some(summarize(app.opts));
                    }
                }
            }
            (Value::Text(t), KeyCode::Backspace) => {
                t.pop();
            }
            (Value::Text(t), KeyCode::Char(c)) if valid_layout(&c.to_string()) && t.len() < 24 => t.push(c),
            (Value::Toggle(b), KeyCode::Char(' ') | KeyCode::Left | KeyCode::Right) => *b = !*b,
            (Value::Pick(list, i), KeyCode::Char(' ') | KeyCode::Right) => *i = (*i + 1) % list.len(),
            (Value::Pick(list, i), KeyCode::Left) => *i = (*i + list.len() - 1) % list.len(),
            (_, KeyCode::Char('q')) => return Ok(false),
            _ => {}
        }
    }
}

fn panel<'a>(theme: &Theme, title: &'a str) -> Block<'a> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(color(theme, "surface")))
        .title(Span::styled(format!(" {title} "), Style::new().fg(color(theme, "accent")).bold()))
        .padding(Padding::horizontal(1))
}

fn draw(frame: &mut Frame, app: &App) {
    let theme = theme::find(app.opts.text("theme"));
    let base = Style::new().fg(color(theme, "fg")).bg(color(theme, "bg"));
    frame.render_widget(Block::new().style(base), frame.area());
    let [header, body, footer] =
        Layout::vertical([Constraint::Length(4), Constraint::Min(0), Constraint::Length(1)])
            .horizontal_margin(2)
            .areas(frame.area());

    let accent = Style::new().fg(color(theme, "accent")).bold();
    let muted = Style::new().fg(color(theme, "muted"));
    frame.render_widget(
        Paragraph::new(vec![
            Line::from(""),
            Line::from(vec![Span::styled(LOGO[0], accent), Span::raw("   A complete Hyprland desktop")]),
            Line::from(vec![Span::styled(LOGO[1], accent), Span::styled("   by Botirocky", muted)]),
        ]),
        header,
    );

    let keys = if let Some(summary) = &app.review {
        let mut lines = Vec::new();
        for (text, heading) in &summary.lines {
            lines.push(Line::styled(text.as_str(), if *heading { accent } else { base }));
        }
        frame.render_widget(
            Paragraph::new(lines)
                .wrap(Wrap { trim: false })
                .scroll((app.scroll, 0))
                .block(panel(theme, "Review")),
            body,
        );
        "Enter install   Esc go back   ↑↓ scroll   q quit"
    } else {
        let [left, right] =
            Layout::horizontal([Constraint::Percentage(56), Constraint::Percentage(44)]).areas(body);
        draw_list(frame, app, theme, left);
        draw_details(frame, app, theme, right);
        "↑↓ move   ←→ or Space change   Enter review   Esc quit"
    };
    frame.render_widget(Paragraph::new(keys).style(muted), footer);
}

fn value_text(item: &Item, selected: bool) -> String {
    match &item.value {
        Value::Toggle(true) => "on".into(),
        Value::Toggle(false) => "off".into(),
        Value::Pick(list, i) if selected => format!("‹ {} ›", list[*i]),
        Value::Pick(list, i) => list[*i].into(),
        Value::Text(t) if selected => format!("{t}▏"),
        Value::Text(t) => t.clone(),
    }
}

fn draw_list(frame: &mut Frame, app: &App, theme: &Theme, area: Rect) {
    let mut lines = Vec::new();
    let mut group = "";
    let mut row = 0;
    for (i, item) in app.opts.0.iter().enumerate() {
        if item.group != group {
            if !group.is_empty() {
                lines.push(Line::from(""));
            }
            group = item.group;
            lines.push(Line::styled(group, Style::new().fg(color(theme, "muted"))));
        }
        let selected = i == app.selected;
        if selected {
            row = lines.len() as u16;
        }
        let value_color = match item.value {
            Value::Toggle(false) => "muted",
            Value::Toggle(true) => "green",
            _ => "accent2",
        };
        let mut line = Line::from(vec![
            Span::raw(format!(" {:<20}", item.label)),
            Span::styled(value_text(item, selected), Style::new().fg(color(theme, value_color))),
        ]);
        if selected {
            line = line.style(Style::new().bg(color(theme, "surface")).bold());
        }
        lines.push(line);
    }
    let block = panel(theme, "Options");
    let visible = block.inner(area).height;
    let scroll = (row + 2).saturating_sub(visible);
    frame.render_widget(Paragraph::new(lines).scroll((scroll, 0)).block(block), area);
}

fn draw_details(frame: &mut Frame, app: &App, theme: &Theme, area: Rect) {
    let [help, system] = Layout::vertical([Constraint::Min(8), Constraint::Length(8)]).areas(area);
    let item = &app.opts.0[app.selected];
    let mut lines = vec![Line::from(item.help)];
    if item.key == "theme" {
        lines.push(Line::from(""));
        lines.push(Line::from(
            ["red", "yellow", "green", "cyan", "blue", "magenta"]
                .map(|c| Span::styled("███ ", Style::new().fg(color(theme, c))))
                .to_vec(),
        ));
    }
    if matches!(&item.value, Value::Text(t) if !valid_layout(t)) {
        lines.push(Line::styled("Enter at least one layout.", Style::new().fg(color(theme, "red"))));
    }
    frame.render_widget(
        Paragraph::new(lines).wrap(Wrap { trim: true }).block(panel(theme, item.label)),
        help,
    );
    let graphics = app.sys.gpus.iter().map(|g| g.label()).collect::<Vec<_>>().join(", ");
    let muted = Style::new().fg(color(theme, "muted"));
    let fact = |name: &'static str, value: String| Line::from(vec![Span::styled(name, muted), Span::raw(value)]);
    frame.render_widget(
        Paragraph::new(vec![
            fact("System    ", app.sys.distro.clone()),
            fact("Graphics  ", if graphics.is_empty() { "not detected".into() } else { graphics }),
            fact("Type      ", if app.sys.battery { "Laptop".into() } else { "Desktop".into() }),
            fact("Login     ", app.sys.login_manager.clone().unwrap_or("none, SDDM will be added".into())),
        ])
        .wrap(Wrap { trim: true })
        .block(panel(theme, "This computer")),
        system,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn draws_at_any_size() {
        let sys = System { keyboard: "us".into(), ..Default::default() };
        let mut opts = Options::defaults(&sys);
        let last = opts.0.len() - 1;
        for (w, h) in [(100, 34), (80, 24), (20, 6), (1, 1)] {
            let app = App { sys: &sys, opts: &mut opts, selected: last, review: None, scroll: 0 };
            let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
            terminal.draw(|f| draw(f, &app)).unwrap();
            let screen = terminal.backend().to_string();
            if w >= 80 {
                assert!(screen.contains("Botirocky") && screen.contains("Firewall"), "{screen}");
            }
        }
    }
}
