use std::io::Write;

use crate::{
    renderer::{Renderer, buffer::Style, error::RenderResult, layout::Rect},
    state::MenuState,
};

impl<W: Write> Renderer<W> {
    pub(super) fn render_menu(&mut self, area: Rect, _state: &MenuState) -> RenderResult<()> {
        self.back.draw_border(area, Style::default());
        self.back.set_str(
            area.x + 1,
            area.y + 1,
            "Menu",
            Style {
                bold: true,
                underline: true,
                ..Default::default()
            },
        );
        Ok(())
    }
}
