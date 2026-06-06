//! All ratatui rendering: the scan progress screen and the browser view.

use std::path::Path;
use std::sync::atomic::Ordering;

use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

use crate::app::App;
use crate::scan::Progress;
use crate::util::human_size;

const BAR_WIDTH: usize = 20;
const SIZE_WIDTH: usize = 9;

/// Full-screen scan progress indicator shown until the scan completes.
pub fn draw_progress(frame: &mut Frame, progress: &Progress, path: &Path) {
    let files = progress.files.load(Ordering::Relaxed);
    let bytes = progress.bytes.load(Ordering::Relaxed);

    let area = frame.area();
    let block = Block::default()
        .borders(Borders::ALL)
        .title(" burrow ");
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("  Scanning {}", path.display()),
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(format!("  {} files · {}", files, human_size(bytes))),
        Line::from(""),
        Line::from(Span::styled(
            "  press q to cancel",
            Style::default().fg(Color::DarkGray),
        )),
    ];
    frame.render_widget(Paragraph::new(lines), inner);
}

/// The main browser view: breadcrumb header, sized list, footer help.
pub fn draw(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // header / breadcrumb
            Constraint::Min(1),    // file list
            Constraint::Length(1), // footer help
        ])
        .split(frame.area());

    draw_header(frame, app, chunks[0]);
    draw_body(frame, app, chunks[1]);
    draw_footer(frame, chunks[2]);
}

fn draw_header(frame: &mut Frame, app: &App, area: Rect) {
    let path = app.tree.path_of(app.current);
    let total = app.tree.nodes[app.current].size;
    let title = format!(" {}  —  {} ", path.display(), human_size(total));
    let p = Paragraph::new(title).style(
        Style::default()
            .fg(Color::Black)
            .bg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    );
    frame.render_widget(p, area);
}

fn draw_body(frame: &mut Frame, app: &App, area: Rect) {
    let children = app.children();
    if children.is_empty() {
        let p = Paragraph::new("  (empty directory)").style(Style::default().fg(Color::DarkGray));
        frame.render_widget(p, area);
        return;
    }

    let parent_size = app.tree.nodes[app.current].size.max(1);
    let total_width = area.width as usize;
    // Fixed layout: "[bar]" (BAR_WIDTH+2) + " " + "100%" (4) + " " + name + " " + size.
    let fixed = (BAR_WIDTH + 2) + 1 + 4 + 1 + 1 + SIZE_WIDTH;
    let name_w = total_width.saturating_sub(fixed).max(3);

    let items: Vec<ListItem> = children
        .iter()
        .map(|&cid| {
            let node = &app.tree.nodes[cid];
            let frac = node.size as f64 / parent_size as f64;
            let filled = ((frac * BAR_WIDTH as f64).round() as usize).min(BAR_WIDTH);
            let bar = format!(
                "[{}{}]",
                "█".repeat(filled),
                "░".repeat(BAR_WIDTH - filled)
            );
            let pct = format!("{:>3}%", (frac * 100.0).round() as u64);

            let raw_name = node.name.to_string_lossy();
            let name_disp = if node.is_dir {
                format!("{}/", raw_name)
            } else {
                raw_name.into_owned()
            };
            let name = fit(&name_disp, name_w);
            let size = format!("{:>w$}", human_size(node.size), w = SIZE_WIDTH);

            let name_style = if node.is_dir {
                Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            let line = Line::from(vec![
                Span::styled(bar, Style::default().fg(frac_color(frac))),
                Span::raw(" "),
                Span::styled(pct, Style::default().fg(Color::Gray)),
                Span::raw(" "),
                Span::styled(name, name_style),
                Span::raw(" "),
                Span::styled(size, Style::default().fg(Color::White)),
            ]);
            ListItem::new(line)
        })
        .collect();

    let list =
        List::new(items).highlight_style(Style::default().add_modifier(Modifier::REVERSED));

    let mut state = ListState::default();
    state.select(Some(app.selected));
    frame.render_stateful_widget(list, area, &mut state);
}

fn draw_footer(frame: &mut Frame, area: Rect) {
    let help = " ↑/↓ move   ⏎/→ open   ⌫/← back   g/G top/bottom   q quit ";
    let p = Paragraph::new(help).style(Style::default().fg(Color::DarkGray));
    frame.render_widget(p, area);
}

/// Pick a color for a size bar based on its fraction of the parent directory.
fn frac_color(frac: f64) -> Color {
    if frac >= 0.5 {
        Color::Red
    } else if frac >= 0.25 {
        Color::LightRed
    } else if frac >= 0.10 {
        Color::Yellow
    } else if frac >= 0.03 {
        Color::Green
    } else {
        Color::Blue
    }
}

/// Truncate (with an ellipsis) or right-pad a string to exactly `width` columns.
fn fit(s: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    let chars: Vec<char> = s.chars().collect();
    if chars.len() > width {
        if width == 1 {
            return "…".to_string();
        }
        let mut t: String = chars[..width - 1].iter().collect();
        t.push('…');
        t
    } else {
        let mut t = s.to_string();
        t.extend(std::iter::repeat(' ').take(width - chars.len()));
        t
    }
}
