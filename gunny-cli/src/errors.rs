//! Errors used by the Gunny CLI.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum VariableParseError {
    #[error("invalid variable syntax")]
    InvalidSyntax,
    #[error("missing variable name")]
    MissingName,
}
