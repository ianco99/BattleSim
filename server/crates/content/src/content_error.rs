use std::io;
use std::path::PathBuf;

use thiserror::Error;

use crate::ContentProblem;

#[derive(Debug, Error)]
pub enum ContentError {
    #[error("Content path {} cannot be read: {source}", path.display())]
    Unreadable { path: PathBuf, source: io::Error },
    #[error("Content file {} is not valid: {source}", path.display())]
    InvalidJson {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("Content file {} is wrong: {source}", path.display())]
    InvalidEntry {
        path: PathBuf,
        source: ContentProblem,
    },
    #[error("A pattern for stat block text is not valid: {source}")]
    InvalidPattern { source: regex::Error },
}
