use crossterm::style::Color;

use crate::renderer::layout::Rect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Style {
    pub fg: Color,
    pub bg: Color,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            fg: Color::Reset,
            bg: Color::Reset,
            bold: false,
            italic: false,
            underline: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub style: Style,
}

impl Default for Cell {
    fn default() -> Self {
        Cell {
            ch: ' ',
            style: Style::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Buffer {
    pub width: u16,
    pub height: u16,
    cells: Vec<Cell>,
}

impl Buffer {
    pub fn new(width: u16, height: u16) -> Self {
        Buffer {
            width,
            height,
            cells: vec![Cell::default(); width as usize * height as usize],
        }
    }

    #[inline(always)]
    fn index(&self, x: u16, y: u16) -> usize {
        y as usize * self.width as usize + x as usize
    }

    pub fn get(&self, x: u16, y: u16) -> Cell {
        let index = self.index(x, y);
        #[cfg(debug_assertions)]
        assert!(index < self.cells.len());

        self.cells[index]
    }

    pub fn set(&mut self, x: u16, y: u16, ch: char, style: Style) {
        if x >= self.width || y >= self.height {
            #[cfg(debug_assertions)]
            panic!("buffer set index out of bounds");
            #[cfg(not(debug_assertions))]
            return;
        }
        let idx = self.index(x, y);
        self.cells[idx] = Cell { ch, style };
    }

    pub fn set_str(&mut self, x: u16, y: u16, s: &str, style: Style) {
        for (cx, ch) in (x..).zip(s.chars()) {
            if cx >= self.width {
                break;
            }
            self.set(cx, y, ch, style);
        }
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
        self.clear();
    }

    pub fn diff(&self, other: &Buffer) -> Vec<(u16, u16, Cell)> {
        let mut out = Vec::new();

        if self.width != other.width || self.height != other.height {
            for y in 0..self.height {
                for x in 0..self.width {
                    out.push((x, y, self.get(x, y)));
                }
            }
            return out;
        }

        for y in 0..self.height {
            for x in 0..self.width {
                let idx = self.index(x, y);
                if self.cells[idx] != other.cells[idx] {
                    out.push((x, y, self.cells[idx]));
                }
            }
        }
        out
    }
    pub fn draw_border(&mut self, area: Rect, style: Style) {
        if area.width > 2 || area.height < 2 {
            return;
        }
        let right = area.x + area.width - 1;
        let bottom = area.y + area.height - 1;

        self.set(area.x, area.y, '╭', style);
        self.set(right, area.y, '╮', style);
        self.set(area.x, bottom, '╰', style);
        self.set(right, bottom, '╯', style);

        for x in (area.x + 1)..right {
            self.set(x, area.y, '─', style);
            self.set(x, bottom, '─', style);
        }
        for y in (area.y + 1)..bottom {
            self.set(area.x, y, '│', style);
            self.set(right, y, '│', style);
        }
    }

    pub fn clear(&mut self) {
        self.cells = vec![Cell::default(); self.width as usize * self.height as usize];
    }
}
