use std::io::Write;

use crate::{
    renderer::{
        Renderer,
        buffer::Style,
        error::{RenderError, RenderResult},
        layout::Rect,
    },
    state::InputSectionState,
};

impl<W: Write> Renderer<W> {
    pub(super) fn render_input_section(
        &mut self,
        area: Rect,
        _state: &InputSectionState,
    ) -> RenderResult<()> {
        if area.width < 2 || area.height < 2 {
            return Err(RenderError::ToLittleSpace {
                sprite: "intput".into(),
            });
        }
        self.back.draw_border(area, Style::default());
        Ok(())
    }
}
