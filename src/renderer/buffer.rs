use crossterm::style::Color;

#[derive(Clone, Copy, PartialEq, Eq)]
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

#[derive(Clone, Copy, PartialEq, Eq)]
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

#[derive(Clone)]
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
        self.cells = vec![Cell::default(); width as usize * height as usize];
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
}
