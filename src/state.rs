#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppState {
    pub side_bar: SideBarState,
    pub output_section: OutputSectionState,
    pub input_section: InputSectionState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SideBarState {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutputSectionState {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputSectionState {}

