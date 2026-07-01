use std::io::{Stdout, Write, stdout};

use crossterm::{
    cursor::MoveTo,
    queue,
    style::{Attribute, Print, ResetColor, SetAttribute, SetBackgroundColor, SetForegroundColor},
};

use crate::{
    renderer::{
        buffer::{Buffer, Style},
        error::{RenderError, RenderResult},
        layout::{Layout, Rect, compute_layout},
        terminal::Terminal,
    },
    state::{AppState, OutputSectionState, SideBarState},
};

pub use layout::point_in_rect;
pub use terminal::install_panic_hook;

mod buffer;
mod error;
mod input_section;
mod layout;
mod menu;
mod terminal;
mod topbar;

#[derive(Debug, Clone)]
pub struct Renderer<W: Write> {
    out: W,
    front: Buffer,
    back: Buffer,
    pub layout: Option<Layout>,
}

impl Renderer<Terminal<Stdout>> {
    pub fn init_default() -> RenderResult<Self> {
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
            layout: compute_layout(width, height, &AppState::default()).ok(),
        }
    }
    /// Returns `(width, height)`
    pub fn size(&self) -> (u16, u16) {
        (self.back.width, self.back.height)
    }

    pub fn back_mut(&mut self) -> &mut Buffer {
        &mut self.back
    }

    pub fn invalidate(&mut self) {
        self.front = Buffer::new(0, 0);
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        self.front.resize(width, height);
        self.back.resize(width, height);

        self.invalidate();
    }

    pub fn refresh(&mut self) -> RenderResult<()> {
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

    fn update_layout(&mut self, state: &AppState) {
        self.layout = compute_layout(self.back.width, self.back.height, state).ok();
    }
    pub fn render(&mut self, state: &AppState) -> RenderResult<()> {
        self.back.clear();
        self.update_layout(state);
        match self.layout {
            Some(layout) => {
                if let Some(menu_rect) = layout.menu {
                    self.render_menu(menu_rect, &state.menu)?;
                }
                if let Some(topbar_rect) = layout.top_bar {
                    self.render_top_bar_section(topbar_rect, &state.top_bar)?;
                }
                if let Some(sidebar_rect) = layout.sidebar {
                    self.render_sideabr_section(sidebar_rect, &state.side_bar)?;
                }
                if let Some(output_rect) = layout.output {
                    self.render_output_section(output_rect, &state.output_section)?;
                }
                if let Some(input_rect) = layout.input {
                    self.render_input_section(input_rect, &state.input_section)?;
                }
            }
            None => self.render_too_small(),
        }

        self.refresh()
    }

    fn render_too_small(&mut self) {
        if self.back.width > 0 && self.back.height > 0 {
            self.back
                .set_str(0, 0, "terminal too small", Style::default());
        }
    }

    fn render_sideabr_section(&mut self, area: Rect, _state: &SideBarState) -> RenderResult<()> {
        if area.width < 2 || area.height < 2 {
            return Err(RenderError::ToLittleSpace {
                sprite: "sidebar".into(),
            });
        }
        self.back.draw_border(area, Style::default());
        Ok(())
    }
    fn render_output_section(
        &mut self,
        area: Rect,
        _state: &OutputSectionState,
    ) -> RenderResult<()> {
        if area.width < 2 || area.height < 2 {
            return Err(RenderError::ToLittleSpace {
                sprite: "output_section".into(),
            });
        }
        Ok(())
    }
}
