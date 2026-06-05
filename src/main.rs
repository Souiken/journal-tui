mod app;
mod data;
mod ui;

use anyhow::Result;
use app::{App, Screen, Tab};
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;
use std::io;
use std::path::PathBuf;

fn main() -> Result<()> {
    // Find substances.json
    let substances_path = find_substances_file()?;
    let journal_path = PathBuf::from("journal.json");

    // Load data
    let substance_file = data::load_substances(&substances_path)?;
    let journal = data::load_journal(&journal_path)?;
    println!("Loaded {} substances", substance_file.substances.len());

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app
    let mut app = App::new(substance_file.substances, journal, journal_path);

    // Run app
    let res = run_app(&mut terminal, &mut app);

    // Restore terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("Error: {}", err);
    }

    Ok(())
}

fn find_substances_file() -> Result<PathBuf> {
    let possible_paths = vec![
        PathBuf::from("resources/Substances.json"),
        PathBuf::from("../psychonautwiki-journal-android/app/src/main/assets/Substances.json"),
        PathBuf::from("Substances.json"),
    ];

    for path in possible_paths {
        if path.exists() {
            return Ok(path);
        }
    }

    anyhow::bail!("Could not find Substances.json. Please place it in the resources/ directory.")
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, app: &mut App) -> Result<()> {
    while app.running {
        terminal.draw(|f| ui::draw(f, app))?;

        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                handle_key(app, key.code, key.modifiers);
            }
        }

        // Clear message after a short time
        if app.message.is_some() {
            app.clear_message();
        }
    }
    Ok(())
}

fn handle_key(app: &mut App, key: KeyCode, modifiers: KeyModifiers) {
    // Ctrl+C to quit
    if key == KeyCode::Char('c') && modifiers.contains(KeyModifiers::CONTROL) {
        app.quit();
        return;
    }

    // Help popup takes priority
    if app.show_help {
        match key {
            KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q') => app.toggle_help(),
            _ => {}
        }
        return;
    }

    // Add ingestion screen
    if app.current_screen == Screen::AddIngestion {
        match key {
            KeyCode::Esc => app.close_add_ingestion(),
            KeyCode::Tab => app.form_next_field(),
            KeyCode::BackTab => app.form_prev_field(),
            KeyCode::Down => app.form_select_next(),
            KeyCode::Up => app.form_select_prev(),
            KeyCode::Enter => { app.submit_ingestion(); }
            KeyCode::Backspace => app.form_pop_char(),
            KeyCode::Char(c) => app.form_push_char(c),
            _ => {}
        }
        return;
    }

    // Confirm delete screen
    if app.current_screen == Screen::ConfirmDelete {
        match key {
            KeyCode::Char('y') | KeyCode::Char('Y') => app.confirm_delete(),
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => app.cancel_delete(),
            _ => {}
        }
        return;
    }

    // Edit ingestion screen
    if app.current_screen == Screen::EditIngestion {
        match key {
            KeyCode::Esc => app.close_edit(),
            KeyCode::Tab => app.form_next_field(),
            KeyCode::BackTab => app.form_prev_field(),
            KeyCode::Down => app.form_select_next(),
            KeyCode::Up => app.form_select_prev(),
            KeyCode::Enter => { app.submit_edit(); }
            KeyCode::Backspace => app.form_pop_char(),
            KeyCode::Char(c) => app.form_push_char(c),
            _ => {}
        }
        return;
    }

    // Detail screen
    if app.current_screen == Screen::SubstanceDetail {
        match key {
            KeyCode::Esc | KeyCode::Backspace => app.close_detail(),
            KeyCode::Char('?') => app.toggle_help(),
            KeyCode::Char('a') => {
                if let Some(idx) = app.selected_substance {
                    app.open_add_ingestion_with_substance(idx);
                }
            }
            KeyCode::Down | KeyCode::Char('j') => app.scroll_detail_down(),
            KeyCode::Up | KeyCode::Char('k') => app.scroll_detail_up(),
            _ => {}
        }
        return;
    }

    // Main screen
    match key {
        KeyCode::Char('?') => app.toggle_help(),
        KeyCode::Char('/') => app.search_focused = !app.search_focused,  // 切换搜索框焦点
        KeyCode::Char('1') => { app.current_tab = Tab::Search; app.search_focused = false; }
        KeyCode::Char('2') => { app.current_tab = Tab::Journal; app.search_focused = false; }
        KeyCode::Char('3') => { app.current_tab = Tab::Stats; app.search_focused = false; }
        KeyCode::Char('4') => { app.current_tab = Tab::Safer; app.search_focused = false; }
        KeyCode::Char('a') if app.current_tab == Tab::Journal && !app.search_focused => {
            app.open_add_ingestion();
        }
        KeyCode::Char('a') if app.current_tab == Tab::Search && !app.search_focused => {
            // Pre-fill with selected substance
            if let Some(&idx) = app.filtered_substances.get(app.selected_index) {
                app.open_add_ingestion_with_substance(idx);
            } else {
                app.open_add_ingestion();
            }
        }
        KeyCode::Char('d') if app.current_tab == Tab::Journal && !app.search_focused => {
            app.request_delete();
        }
        KeyCode::Char('e') if app.current_tab == Tab::Journal && !app.search_focused => {
            app.request_edit();
        }
        KeyCode::Tab => { app.next_tab(); app.search_focused = false; }
        KeyCode::BackTab => { app.prev_tab(); app.search_focused = false; }
        KeyCode::Down | KeyCode::Char('j') if !app.search_focused => app.select_next(),
        KeyCode::Up | KeyCode::Char('k') if !app.search_focused => app.select_prev(),
        KeyCode::Enter if !app.search_focused => app.open_detail(),
        KeyCode::Esc => {
            if app.search_focused {
                app.search_focused = false;
            } else {
                if app.current_tab == Tab::Journal {
                    app.journal_clear_search();
                } else {
                    app.clear_search();
                }
            }
        }
        KeyCode::Backspace if app.search_focused => {
            if app.current_tab == Tab::Journal {
                app.journal_pop_char();
            } else {
                app.pop_char();
            }
        }
        KeyCode::Char('u') if modifiers.contains(KeyModifiers::CONTROL) && app.search_focused => {
            if app.current_tab == Tab::Journal {
                app.journal_clear_search();
            } else {
                app.clear_search();
            }
        }
        KeyCode::Char(c) if app.search_focused => {
            if app.current_tab == Tab::Journal {
                app.journal_push_char(c);
            } else {
                app.push_char(c);
            }
        }
        _ => {}
    }
}
