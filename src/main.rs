mod app;
mod scan;
mod ui;
mod util;

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};

use app::App;
use scan::{Progress, Tree};

fn main() -> std::io::Result<()> {
    // Resolve the path to scan: first CLI arg, else $HOME, else current dir.
    let raw = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
        });
    let scan_path = std::fs::canonicalize(&raw).unwrap_or(raw);
    if !scan_path.is_dir() {
        eprintln!("burrow: '{}' is not a directory", scan_path.display());
        std::process::exit(1);
    }

    let mut terminal = ratatui::init();

    // Run the scan on a background thread so the progress screen stays responsive.
    let progress = Arc::new(Progress::new());
    let scan_path_thread = scan_path.clone();
    let progress_thread = Arc::clone(&progress);
    let handle = thread::spawn(move || scan::scan(&scan_path_thread, &progress_thread));

    // Progress phase: render until the scan reports done (or the user cancels).
    let mut cancelled = false;
    loop {
        terminal.draw(|f| ui::draw_progress(f, &progress, &scan_path))?;
        if progress.done.load(Ordering::Relaxed) {
            break;
        }
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press
                    && matches!(key.code, KeyCode::Char('q') | KeyCode::Esc)
                {
                    cancelled = true;
                    break;
                }
            }
        }
    }

    if cancelled {
        ratatui::restore();
        return Ok(());
    }

    let tree: Tree = handle.join().expect("scan thread panicked");
    let mut app = App::new(tree);

    // Browse phase: redraw on every input event, navigate the tree.
    loop {
        terminal.draw(|f| ui::draw(f, &app))?;
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                continue;
            }
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
                KeyCode::Down | KeyCode::Char('j') => app.move_down(),
                KeyCode::Up | KeyCode::Char('k') => app.move_up(),
                KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => app.enter(),
                KeyCode::Backspace | KeyCode::Left | KeyCode::Char('h') => app.go_up(),
                KeyCode::Char('g') => app.jump_top(),
                KeyCode::Char('G') => app.jump_bottom(),
                _ => {}
            }
        }
        if app.should_quit {
            break;
        }
    }

    ratatui::restore();
    Ok(())
}
