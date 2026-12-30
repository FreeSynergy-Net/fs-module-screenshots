//! The one error type of the take.
//!
//! Pattern: Error enum (thiserror), one variant per refusal.

use std::path::PathBuf;

/// Why a take did not produce a picture.
#[derive(Debug, thiserror::Error)]
pub enum TakeError {
    /// The command line is wrong.
    #[error("usage: {0}")]
    Usage(String),
    /// The virtual X server could not be started or reached.
    #[error("display: {0}")]
    Display(String),
    /// The program could not be started.
    #[error("program: {0}")]
    Program(String),
    /// No window was visible after the wait.
    #[error("no window appeared")]
    NoWindow,
    /// The window is larger than the cap; no pixel was read.
    #[error("window of {width}x{height} is larger than {limit} pixels")]
    TooLarge {
        /// Width of the window.
        width: u32,
        /// Height of the window.
        height: u32,
        /// The cap in pixels.
        limit: u64,
    },
    /// The server answered pixels that do not fit the window.
    #[error("pixel data does not fit the window: {0}")]
    BadPixels(String),
    /// The output path is a link or not a regular file.
    #[error("refusing output path {0}: it is a link or not a regular file")]
    BadOutput(PathBuf),
    /// A file operation failed.
    #[error("{context}: {source}")]
    Io {
        /// What was being done.
        context: String,
        /// The cause.
        source: std::io::Error,
    },
    /// The PNG could not be encoded.
    #[error("png: {0}")]
    Png(String),
}

impl TakeError {
    /// An I/O error with the thing that was being done.
    pub fn io(context: impl Into<String>, source: std::io::Error) -> Self {
        Self::Io {
            context: context.into(),
            source,
        }
    }
}
