use std::io::Write;

use crate::{
    renderer::{
        Renderer,
        buffer::Style,
        error::{RenderError, RenderResult},
        layout::{Rect, TopBarLayout},
    },
    state::TopBarState,
};

impl<W: Write> Renderer<W> {
    pub(super) fn render_top_bar_section(
        &mut self,
        layout: TopBarLayout,
        _state: &TopBarState,
    ) -> RenderResult<()> {
        if layout.area.width < 2 || layout.area.height < 2 {
            return Err(RenderError::ToLittleSpace {
                sprite: "topbar".into(),
            });
        }
        self.back.draw_border(layout.area, Style::default());
        self.render_close_btn(layout.close_btn)?;
        self.render_toggle_sidebar_btn(layout.side_bar_toggle)?;
        Ok(())
    }
    fn render_close_btn(&mut self, area: Rect) -> RenderResult<()> {
        let style = Style::default();
        // draw left border
        for i in 0..area.height {
            self.back.set(area.x, area.y + i, '│', style);
        }
        // NOTE: we dont draw a right border, assuming it is flush to the right of top bar!

        self.back.set_str(area.x + 2, area.y, "close", style);

        Ok(())
    }
    fn render_toggle_sidebar_btn(&mut self, area: Rect) -> RenderResult<()> {
        let style = Style::default();
        // draw right border
        for i in 0..area.height {
            self.back.set(area.x + area.width, area.y + i, '│', style);
        }
        // NOTE: we dont draw a left border, assuming it is flush to the left of top bar!
        self.back.set_str(area.x + 2, area.y, "▐◀", style);
        Ok(())
    }
}
