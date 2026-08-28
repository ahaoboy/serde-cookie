//! Error types for the `serde-cookie` crate.

use thiserror::Error;

/// Errors that can occur while parsing a Netscape cookie file.
#[derive(Debug, Error)]
pub enum Error {
    /// An I/O error occurred while reading the input.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// A cookie line had the wrong number of tab-separated fields.
    #[error("invalid cookie line (line {line}): expected {expected} fields, found {found}")]
    InvalidFieldCount {
        /// The 1-based line number where the error occurred.
        line: usize,
        /// The number of fields expected.
        expected: usize,
        /// The number of fields actually found.
        found: usize,
    },

    /// A boolean column (e.g. secure / include subdomains) was not `TRUE` or `FALSE`.
    #[error("invalid boolean value `{value}` at line {line}: expected TRUE or FALSE")]
    InvalidBoolean {
        /// The 1-based line number where the error occurred.
        line: usize,
        /// The offending value.
        value: String,
    },

    /// The expiry column could not be parsed as a Unix timestamp.
    #[error("invalid expiry `{value}` at line {line}: not a valid integer timestamp")]
    InvalidExpiry {
        /// The 1-based line number where the error occurred.
        line: usize,
        /// The offending value.
        value: String,
    },

    /// A JSON serialization/deserialization error (only with the `cli` feature).
    #[cfg(feature = "cli")]
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

/// A convenience alias for `Result<T, Error>`.
pub type Result<T> = std::result::Result<T, Error>;
