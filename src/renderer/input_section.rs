use std::io::Write;

use crate::{
    renderer::{
        Renderer,
        buffer::Style,
        error::{RenderError, RenderResult},
        layout::{InputLayout, Rect},
    },
    state::InputSectionState,
};

impl<W: Write> Renderer<W> {
    pub(super) fn render_input_section(
        &mut self,
        layout: InputLayout,
        _state: &InputSectionState,
    ) -> RenderResult<()> {
        if layout.area.width < 2 || layout.area.height < 2 {
            return Err(RenderError::ToLittleSpace {
                sprite: "intput".into(),
            });
        }
        self.back.draw_border(layout.area, Style::default());
        self.back.set(
            layout.area.x + 2,
            layout.area.y + layout.area.height - 2,
            '>',
            Style::default(),
        );
        self.render_input_text(layout.text_area, _state)?;
        Ok(())
    }

    fn render_input_text(&mut self, area: Rect, state: &InputSectionState) -> RenderResult<()> {
        let max_line_len = area.width as usize;
        let wrapped_lines: Vec<String> = state
            .input_text
            .lines()
            .flat_map(|line| {
                line.chars()
                    .collect::<Vec<_>>()
                    .chunks(max_line_len)
                    .map(|chunk| chunk.iter().collect::<String>())
                    .collect::<Vec<_>>()
            })
            .collect();

        let visible_height = area.height as usize;

        let end = wrapped_lines
            .len()
            .saturating_sub(state.scroll_line as usize);
        let start = end.saturating_sub(visible_height);

        let rendered = end - start;
        let y_offset = visible_height - rendered;

        for (i, line) in wrapped_lines[start..end].iter().enumerate() {
            self.back.set_str(
                area.x,
                area.y + (y_offset + i) as u16,
                line,
                Style::default(),
            );
        }

        Ok(())
    }
}
