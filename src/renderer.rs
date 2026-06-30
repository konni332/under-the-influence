use std::io::{self, Stdout, Write, stdout};

use crossterm::{
    cursor::MoveTo,
    queue,
    style::{Attribute, Print, ResetColor, SetAttribute, SetBackgroundColor, SetForegroundColor},
};

use crate::renderer::{
    buffer::{Buffer, Style},
    terminal::Terminal,
};

mod buffer;
mod terminal;

pub struct Renderer<W: Write> {
    out: W,
    front: Buffer,
    back: Buffer,
}

impl Renderer<Terminal<Stdout>> {
    pub fn init_default() -> io::Result<Self> {
        let (width, height) = crossterm::terminal::size()?;
        Ok(Self::new(Terminal::init(stdout())?, width, height))
    }
}

impl<W: Write> Renderer<W> {
    pub fn new(out: W, width: u16, height: u16) -> Self {
        Renderer {
            out,
            front: Buffer::new(width, height),
            back: Buffer::new(width, height),
        }
    }

    pub fn back_mut(&mut self) -> &mut Buffer {
        &mut self.back
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.front.resize(width, height);
        self.back.resize(width, height);
    }

    pub fn refresh(&mut self) -> io::Result<()> {
        let changes = self.back.diff(&self.front);

        let mut last_style: Option<Style> = None;
        let mut last_pos: Option<(u16, u16)> = None;

        for (x, y, cell) in &changes {
            let (x, y, cell) = (*x, *y, *cell);

            if last_pos != Some((x, y)) {
                queue!(self.out, MoveTo(x, y))?;
            }

            if last_style != Some(cell.style) {
                queue!(self.out, ResetColor)?;
                queue!(self.out, SetForegroundColor(cell.style.fg))?;
                queue!(self.out, SetBackgroundColor(cell.style.bg))?;
                if cell.style.bold {
                    queue!(self.out, SetAttribute(Attribute::Bold))?;
                }
                if cell.style.italic {
                    queue!(self.out, SetAttribute(Attribute::Italic))?;
                }
                if cell.style.underline {
                    queue!(self.out, SetAttribute(Attribute::Underlined))?;
                }
                last_style = Some(cell.style);
            }

            queue!(self.out, Print(cell.ch))?;
            last_pos = Some((x + 1, y));
        }

        self.out.flush()?;
        self.front = self.back.clone();
        Ok(())
    }
}
