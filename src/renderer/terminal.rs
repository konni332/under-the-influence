use std::{
    env,
    io::{self, Write, stdout},
};

use crossterm::{
    cursor::{Hide, Show},
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};

use crate::renderer::error::RenderResult;

#[derive(Debug)]
pub struct Terminal<W: Write> {
    inner: W,
    unicode: bool,
    pending: Vec<u8>,
}

impl<W: Write> Terminal<W> {
    pub fn init(inner: W) -> RenderResult<Self> {
        enable_raw_mode()?;

        let mut term = Terminal {
            inner,
            unicode: detect_unicode_support(),
            pending: Vec::new(),
        };
        execute!(term.inner, EnterAlternateScreen, Hide, EnableMouseCapture)?;
        Ok(term)
    }
}

impl<W: Write> Write for Terminal<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.unicode {
            return self.inner.write(buf);
        }

        self.pending.extend_from_slice(buf);

        let (valid, consumed) = match std::str::from_utf8(&self.pending) {
            Ok(s) => (s, self.pending.len()),
            Err(e) => {
                let valid_up_to = e.valid_up_to();
                // SAFETY: [..valid_up_to] is checked valid utf8 by from_utf8 above
                let s = unsafe { std::str::from_utf8_unchecked(&self.pending[..valid_up_to]) };
                (s, valid_up_to)
            }
        };

        let mut out = String::with_capacity(valid.len());
        for ch in valid.chars() {
            out.push(ascii_fallback(ch));
        }
        self.inner.write_all(out.as_bytes())?;
        self.pending.drain(..consumed);

        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

impl<W: Write> Drop for Terminal<W> {
    fn drop(&mut self) {
        let _ = execute!(self.inner, DisableMouseCapture, Show, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

/// Translate UI chrome glyphs to ascii; anything else non-ascii becomes '?'.
fn ascii_fallback(ch: char) -> char {
    match ch {
        '─' => '-',
        '│' => '|',
        '╭' | '╮' | '╰' | '╯' | '┬' => '+',
        '▸' => '>',
        c if c.is_ascii() => c,
        _ => '?',
    }
}

fn detect_unicode_support() -> bool {
    if let Ok(val) = env::var("OLLAMA_TUI_ASCII")
        && (val == "1" || val.eq_ignore_ascii_case("true"))
    {
        return false;
    }
    if env::var("TERM").map(|t| t == "dumb").unwrap_or(false) {
        return false;
    }
    for var in ["LC_ALL", "LC_CTYPE", "LANG"] {
        if let Ok(val) = env::var(var) {
            if val.is_empty() {
                continue;
            }
            let upper = val.to_uppercase();
            return upper.contains("UTF-8") || upper.contains("UTF8");
        }
    }
    true
}

pub fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = disable_raw_mode();
        let _ = execute!(stdout(), LeaveAlternateScreen, Show);
        default_hook(info);
    }));
}
