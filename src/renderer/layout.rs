use crate::{
    renderer::error::{RenderError, RenderResult},
    state::AppState,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub sidebar: Option<Rect>,
    pub top_bar: Option<TopBarLayout>,
    pub output: Option<Rect>,
    pub input: Option<InputLayout>,
    pub menu: Option<Rect>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TopBarLayout {
    pub area: Rect,
    pub close_btn: Rect,
    pub side_bar_toggle: Rect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputLayout {
    pub area: Rect,
    pub text_area: Rect,
}

const TOP_BAR_MIN_HEIGHT: u16 = 3;

const SIDEBAR_MIN_WIDTH: u16 = 20;
const SIDEBAR_PCT: u16 = 20;

const OUTPUT_MIN_WIDTH: u16 = 30;
const OUTPUT_MIN_HEIGHT: u16 = 5;

const INPUT_MIN_HEIGHT: u16 = 3;
const INPUT_PCT: u16 = 15;

const MENU_MIN_HEIGHT: u16 = 3;
const MENU_MIN_WIDTH: u16 = 6;

fn percentage(total: u16, pct: u16) -> u16 {
    ((total as u32 * pct as u32) / 100) as u16
}

pub fn compute_layout(
    total_width: u16,
    total_height: u16,
    state: &AppState,
) -> RenderResult<Layout> {
    if state.menu.open {
        if total_width < MENU_MIN_WIDTH {
            return Err(RenderError::ToLittleSpace {
                sprite: "layout (width)".into(),
            });
        }
        if total_height < MENU_MIN_HEIGHT {
            return Err(RenderError::ToLittleSpace {
                sprite: "layout (height)".into(),
            });
        }

        return Ok(Layout {
            menu: Some(Rect {
                x: 0,
                y: 0,
                width: total_width,
                height: total_height,
            }),
            sidebar: None,
            top_bar: None,
            output: None,
            input: None,
        });
    }

    let sidebar_open = state.side_bar.open;
    let sidebar_min_width = if sidebar_open { SIDEBAR_MIN_WIDTH } else { 0 };

    let required_width = sidebar_min_width + OUTPUT_MIN_WIDTH;
    if total_width < required_width {
        return Err(RenderError::ToLittleSpace {
            sprite: "layout (width)".into(),
        });
    }

    let required_height = TOP_BAR_MIN_HEIGHT + OUTPUT_MIN_HEIGHT + INPUT_MIN_HEIGHT;
    if total_height < required_height {
        return Err(RenderError::ToLittleSpace {
            sprite: "layout (height)".into(),
        });
    }

    let top_bar_height = TOP_BAR_MIN_HEIGHT;
    let remaining_height = total_height - top_bar_height;

    let sidebar_width = if sidebar_open {
        percentage(total_width, SIDEBAR_PCT)
            .max(SIDEBAR_MIN_WIDTH)
            .min(total_width - OUTPUT_MIN_WIDTH)
    } else {
        0
    };

    let input_height = percentage(remaining_height, INPUT_PCT)
        .max(INPUT_MIN_HEIGHT)
        .min(remaining_height - OUTPUT_MIN_HEIGHT);

    let output_height = remaining_height - input_height;
    let content_width = total_width - sidebar_width;

    let sidebar = if sidebar_open {
        Some(Rect {
            x: 0,
            y: top_bar_height,
            width: sidebar_width,
            height: remaining_height,
        })
    } else {
        None
    };
    let topbar_area = Rect {
        x: 0,
        y: 0,
        width: total_width,
        height: top_bar_height,
    };
    let top_bar = Some(TopBarLayout {
        area: topbar_area,
        close_btn: close_btn_rect(topbar_area),
        side_bar_toggle: toggle_side_bar_rect(topbar_area),
    });
    let input_width = percentage(content_width, 50);
    let input = Some(InputLayout {
        area: Rect {
            x: sidebar_width + percentage(content_width, 25),
            y: top_bar_height + output_height,
            width: input_width,
            height: input_height,
        },
        text_area: Rect {
            x: sidebar_width + 4,
            y: top_bar_height + output_height + 1,
            width: input_width - 5,
            height: input_height - 2,
        },
    });

    let output_width = percentage(content_width, 50);
    let output = Some(Rect {
        x: sidebar_width + percentage(content_width, 25),
        y: top_bar_height,
        width: output_width,
        height: output_height,
    });

    Ok(Layout {
        top_bar,
        sidebar,
        output,
        input,
        menu: None,
    })
}

pub fn close_btn_rect(top_bar: Rect) -> Rect {
    Rect {
        x: top_bar.x + top_bar.width.saturating_sub(9),
        y: top_bar.y + 1,
        width: 9,
        height: top_bar.height.saturating_sub(2),
    }
}

pub fn toggle_side_bar_rect(top_bar: Rect) -> Rect {
    Rect {
        x: top_bar.x + 1,
        y: top_bar.y + 1,
        width: 6,
        height: top_bar.height.saturating_sub(2),
    }
}

pub fn point_in_rect(x: u16, y: u16, rect: Rect) -> bool {
    x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height
}
