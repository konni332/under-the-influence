use std::time::Duration;

use tokio::time::interval;
use uti_core::{
    FRAME_RATE,
    input::{handle_event, spawn_input_thread},
    renderer::Renderer,
    state::AppState,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    uti_core::renderer::install_panic_hook();
    let mut renderer = Renderer::init_default()?;

    let mut state = AppState::default();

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
                if handle_event(ev, &mut state, &mut renderer)? {
                    break;
                }
            }
        }
    }
    Ok(())
}
