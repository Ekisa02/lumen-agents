use thiserror::Error;

#[derive(Error, Debug)]
pub enum FrameworkError {
    #[error("NotFound: {0}")]
    NotFound(String),

    #[error("InvalidInput: {0}")]
    InvalidInput(String),

    #[error("Internal: {0}")]
    Internal(String),
}
