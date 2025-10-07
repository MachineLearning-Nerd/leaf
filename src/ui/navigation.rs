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

    // If TOC is open, handle TOC-specific keys
    if app.toc_open {
        return handle_toc_key_event(app, key);
    }

    // Normal reading mode keys
    match key.code {
        // Quit
        KeyCode::Char('q') | KeyCode::Esc => {
            app.quit();
        }

        // Toggle TOC
        KeyCode::Char('t') => {
            app.toggle_toc();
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

/// Handle keyboard events when TOC modal is open
fn handle_toc_key_event(app: &mut AppState, key: KeyEvent) -> crate::Result<()> {
    match key.code {
        // Close TOC
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('t') => {
            app.close_toc();
        }

        // Navigate TOC down
        KeyCode::Char('j') | KeyCode::Down => {
            app.toc_next();
        }

        // Navigate TOC up
        KeyCode::Char('k') | KeyCode::Up => {
            app.toc_previous();
        }

        // Jump to first TOC item
        KeyCode::Char('g') | KeyCode::Home => {
            app.toc_first();
        }

        // Jump to last TOC item
        KeyCode::Char('G') | KeyCode::End => {
            app.toc_last();
        }

        // Page down in TOC
        KeyCode::Char(' ') | KeyCode::PageDown => {
            app.toc_page_down();
        }

        // Page up in TOC
        KeyCode::Char('b') | KeyCode::PageUp => {
            app.toc_page_up();
        }

        // Jump to selected chapter
        KeyCode::Enter => {
            app.jump_to_toc_selection()?;
        }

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
