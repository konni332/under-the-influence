use std::io::Write;

use crate::{
    renderer::{Renderer, buffer::Style, error::RenderResult, layout::Rect},
    state::MenuState,
};

impl<W: Write> Renderer<W> {
    pub(super) fn render_menu(&mut self, area: Rect, _state: &MenuState) -> RenderResult<()> {
        let selected_style = Style {
            bold: true,
            underline: true,
            ..Default::default()
        };
        let _unselected_style = Style {
            bold: true,
            ..Default::default()
        };
        self.back.draw_border(area, Style::default());
        self.back.set_str(0, 0, "Quit", selected_style);
        Ok(())
    }
}
