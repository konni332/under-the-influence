use std::time::Duration;

use crossterm::event::{Event, KeyCode};
use tokio::time::interval;
use uti_core::{
    FRAME_RATE, input::handle_event, renderer::Renderer, spawn_input_thread, state::AppState,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut renderer = Renderer::init_default()?;

    let state = AppState::default();

    let mut events = spawn_input_thread();
    let mut ticker = interval(Duration::from_millis(1000 / FRAME_RATE));
    loop {
        tokio::select! {
            _ = ticker.tick() => {
                renderer.render(&state)?;
            }
            maybe_event = events.recv() => {
                let Some(ev) = maybe_event else {
                    break;
                };
                match ev {
                    Event::Key(key) if key.code == KeyCode::Esc => break,
                    _ => handle_event(ev, &mut renderer)?,
                }
            }
        }
    }
    Ok(())
}
