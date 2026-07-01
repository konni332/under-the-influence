use thiserror::Error;

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("to little space to render '{sprite}'")]
    ToLittleSpace { sprite: String },

    #[error("font error: {0}")]
    FontError(String),
}

pub type RenderResult<T> = Result<T, RenderError>;
