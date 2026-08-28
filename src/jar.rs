//! A jar (collection) of cookies parsed from a Netscape HTTP Cookie File.

use std::fmt;
use std::io::Read;
use std::ops::{Deref, DerefMut};
use std::path::Path;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::cookie::Cookie;
use crate::error::{Error, Result};

/// A collection of cookies parsed from a Netscape HTTP Cookie File.
///
/// The Netscape text format is available via [`Display`], [`FromStr`] and
/// [`to_cookie_string`]. Through [`serde`], the jar serializes as a JSON array
/// of [`Cookie`] objects.
///
/// [`to_cookie_string`]: CookieJar::to_cookie_string
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CookieJar(Vec<Cookie>);

impl CookieJar {
    /// Create a new, empty cookie jar.
    pub fn new() -> Self {
        Self::default()
    }

    /// Parse Netscape cookie-file text. Comment lines (starting with `#`) and
    /// blank lines are skipped. CRLF line endings are handled automatically.
    pub fn parse_str(input: &str) -> Result<Self> {
        let mut cookies = Vec::new();
        for (i, line) in input.lines().enumerate() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            cookies.push(Cookie::parse(line, i + 1)?);
        }
        Ok(Self(cookies))
    }

    /// Parse a cookie file from any readable source.
    pub fn parse<R: Read>(mut reader: R) -> Result<Self> {
        let mut buf = String::new();
        reader.read_to_string(&mut buf)?;
        Self::parse_str(&buf)
    }

    /// Parse a cookie file from a path on disk.
    pub fn from_path<P: AsRef<Path>>(path: P) -> Result<Self> {
        Self::parse(std::fs::File::open(path)?)
    }

    /// Serialize the jar back into Netscape cookie-file text.
    pub fn to_cookie_string(&self) -> String {
        let mut out = String::with_capacity(self.len() * 64);
        for cookie in self.iter() {
            out.push_str(&cookie.to_cookie_line());
            out.push('\n');
        }
        out
    }
}

impl Deref for CookieJar {
    type Target = Vec<Cookie>;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for CookieJar {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl FromStr for CookieJar {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse_str(s)
    }
}

impl fmt::Display for CookieJar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_cookie_string())
    }
}
