use std::{io::Write, thread};

use crossterm::event::{
    self,
    Event::{self},
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use tokio::sync::mpsc;

use crate::{
    renderer::{Renderer, point_in_rect},
    state::AppState,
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
        Event::Key(key)
            if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) =>
        {
            Ok(true)
        }
        Event::Key(key) => handle_key_event(state, key),
        Event::Resize(w, h) => {
            renderer.resize(w, h);
            Ok(false)
        }
        Event::Mouse(mouse) => Ok(handle_mouse_event(mouse, state, renderer)),
        _ => Ok(false),
    }
}

fn handle_mouse_event<W: Write>(
    mouse: MouseEvent,
    state: &mut AppState,
    renderer: &mut Renderer<W>,
) -> bool {
    if !matches!(mouse.kind, MouseEventKind::Down(MouseButton::Left)) {
        return false;
    }

    let Some(layout) = renderer.layout else {
        return false;
    };
    let Some(top_bar) = layout.top_bar else {
        return false;
    };
    let close_btn_rect = top_bar.close_btn;
    if point_in_rect(mouse.column, mouse.row, close_btn_rect) {
        return true;
    }
    let toggle_side_bar_rect = top_bar.side_bar_toggle;
    if point_in_rect(mouse.column, mouse.row, toggle_side_bar_rect) {
        state.side_bar.open = !state.side_bar.open;
        return false;
    }

    false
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
        _ => Ok(false),
    }
}
