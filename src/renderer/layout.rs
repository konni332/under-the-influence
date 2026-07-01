use crate::renderer::error::{RenderError, RenderResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub sidebar: Rect,
    pub output: Rect,
    pub input: Rect,
}

const SIDEBAR_MIN_WIDTH: u16 = 20;
const SIDEBAR_PCT: u16 = 20;

const OUTPUT_MIN_WIDTH: u16 = 30;
const OUTPUT_MIN_HEIGHT: u16 = 5;

const INPUT_MIN_HEIGHT: u16 = 3;
const INPUT_PCT: u16 = 15;

fn percentage(total: u16, pct: u16) -> u16 {
    ((total as u32 * pct as u32) / 100) as u16
}

pub fn compute_layout(total_width: u16, total_height: u16) -> RenderResult<Layout> {
    let required_width = SIDEBAR_MIN_WIDTH + OUTPUT_MIN_WIDTH;
    if total_width < required_width {
        return Err(RenderError::ToLittleSpace {
            sprite: "layout (width)".into(),
        });
    }

    let required_height = OUTPUT_MIN_HEIGHT + INPUT_MIN_HEIGHT;
    if total_height < required_height {
        return Err(RenderError::ToLittleSpace {
            sprite: "layout (height)".into(),
        });
    }

    let sidebar_width = percentage(total_width, SIDEBAR_PCT)
        .max(SIDEBAR_MIN_WIDTH)
        .min(total_width - OUTPUT_MIN_WIDTH);

    let input_height = percentage(total_height, INPUT_PCT)
        .max(INPUT_MIN_HEIGHT)
        .min(total_height - OUTPUT_MIN_HEIGHT);

    let output_height = total_height - input_height;
    let content_width = total_width - sidebar_width;

    Ok(Layout {
        sidebar: Rect {
            x: 0,
            y: 0,
            width: sidebar_width,
            height: total_height,
        },
        output: Rect {
            x: sidebar_width,
            y: 0,
            width: content_width,
            height: output_height,
        },
        input: Rect {
            x: sidebar_width,
            y: output_height,
            width: content_width,
            height: input_height,
        },
    })
}
