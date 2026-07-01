use std::thread;

use crossterm::event::{self, Event};
use tokio::sync::mpsc;

pub mod input;
pub mod renderer;
pub mod state;

pub const FRAME_RATE: u64 = 30;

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
