use std::io::Write;

use crossterm::event::{
    Event::{self},
    KeyCode, KeyEvent,
};

use crate::renderer::Renderer;

pub fn handle_event<W: Write>(event: Event, renderer: &mut Renderer<W>) -> anyhow::Result<()> {
    match event {
        Event::Key(key) => handle_key_event(key)?,
        Event::Resize(w, h) => renderer.resize(w, h),
        _ => {}
    }
    Ok(())
}

fn handle_key_event(key: KeyEvent) -> anyhow::Result<()> {
    match key.code {
        KeyCode::Esc => unreachable!("should already be handled in main loop"),
        _ => {}
    }
    Ok(())
}
