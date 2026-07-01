use std::{io::Write, thread};

use crossterm::event::{
    self,
    Event::{self},
    KeyCode, KeyEvent,
};
use tokio::sync::mpsc;

use crate::renderer::Renderer;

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
pub fn handle_event<W: Write>(event: Event, renderer: &mut Renderer<W>) -> anyhow::Result<bool> {
    match event {
        Event::Key(key) => handle_key_event(key),
        Event::Resize(w, h) => {
            renderer.resize(w, h);
            Ok(false)
        }
        _ => Ok(false),
    }
}

fn handle_key_event(key: KeyEvent) -> anyhow::Result<bool> {
    match key.code {
        KeyCode::Esc => Ok(true),
        _ => Ok(false),
    }
}
