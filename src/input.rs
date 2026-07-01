use std::{io::Write, thread};

use crossterm::event::{
    self,
    Event::{self},
    KeyCode, KeyEvent,
};
use tokio::sync::mpsc;

use crate::{
    renderer::Renderer,
    state::{AppState, MenuOption},
};

pub fn spawn_input_thread() -> mpsc::UnboundedReceiver<Event> {
    let (tx, rx) = mpsc::unbounded_channel();

    thread::spawn(move || {
        while let Ok(ev) = event::read() {
            if tx.send(ev).is_err() {
                break;
            }
        }
    });

    rx
}

/// Returns `true` if the app should quit
pub fn handle_event<W: Write>(
    event: Event,
    state: &mut AppState,
    renderer: &mut Renderer<W>,
) -> anyhow::Result<bool> {
    match event {
        Event::Key(key) => handle_key_event(state, key),
        Event::Resize(w, h) => {
            renderer.resize(w, h);
            Ok(false)
        }
        _ => Ok(false),
    }
}

fn handle_key_event(state: &mut AppState, key: KeyEvent) -> anyhow::Result<bool> {
    if state.menu.open {
        return handle_menu_key_event(state, key);
    }
    match key.code {
        KeyCode::Esc => {
            state.menu.open = true;
            Ok(false)
        }
        _ => Ok(false),
    }
}

fn handle_menu_key_event(state: &mut AppState, key: KeyEvent) -> anyhow::Result<bool> {
    match key.code {
        KeyCode::Esc => {
            state.menu.open = false;
            Ok(false)
        }
        KeyCode::Enter => match state.menu.selected_option {
            MenuOption::Quit => Ok(true),
        },
        KeyCode::Up => Ok(false),
        KeyCode::Down => Ok(false),
        _ => Ok(false),
    }
}
