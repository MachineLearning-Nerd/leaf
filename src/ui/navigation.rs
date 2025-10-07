// Keyboard navigation handling
use super::app::AppState;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use std::time::Duration;

/// Handle keyboard navigation events
pub fn handle_key_event(app: &mut AppState, key: KeyEvent) -> crate::Result<()> {
    // Only handle key press events (not release/repeat)
    if key.kind != KeyEventKind::Press {
        return Ok(());
    }

    match key.code {
        // Quit
        KeyCode::Char('q') | KeyCode::Esc => {
            app.quit();
        }

        // Scroll down (vim-style)
        KeyCode::Char('j') | KeyCode::Down => {
            app.scroll_down(1);
        }

        // Scroll up (vim-style)
        KeyCode::Char('k') | KeyCode::Up => {
            app.scroll_up(1);
        }

        // Page down
        KeyCode::Char(' ') | KeyCode::PageDown => {
            app.scroll_down(20);
        }

        // Page up
        KeyCode::Char('b') | KeyCode::PageUp => {
            app.scroll_up(20);
        }

        // Next chapter
        KeyCode::Char('n') | KeyCode::Right => {
            app.next_chapter()?;
        }

        // Previous chapter
        KeyCode::Char('p') | KeyCode::Left => {
            app.prev_chapter()?;
        }

        // First chapter
        KeyCode::Char('g') | KeyCode::Home => {
            app.first_chapter()?;
        }

        // Last chapter
        KeyCode::Char('G') | KeyCode::End => {
            app.last_chapter()?;
        }

        // TODO: Phase 8 - Add search with '/'
        _ => {}
    }

    Ok(())
}

/// Poll for keyboard events with timeout
pub fn poll_event(timeout: Duration) -> std::io::Result<Option<Event>> {
    if event::poll(timeout)? {
        Ok(Some(event::read()?))
    } else {
        Ok(None)
    }
}
