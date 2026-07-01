#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AppState {
    pub menu: MenuState,
    pub side_bar: SideBarState,
    pub top_bar: TopBarState,
    pub output_section: OutputSectionState,
    pub input_section: InputSectionState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MenuState {
    pub open: bool,
    pub selected_option: MenuOption,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuOption {
    #[default]
    Quit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SideBarState {
    pub open: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TopBarState {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OutputSectionState {}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InputSectionState {
    pub input_text: String,
    pub scroll_line: u16,
    pub focused: bool,
}
