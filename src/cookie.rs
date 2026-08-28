//! A single cookie parsed from a Netscape HTTP Cookie File.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// The number of tab-separated fields in a Netscape cookie line.
const FIELD_COUNT: usize = 7;

/// A single cookie record.
///
/// The Netscape cookie file format stores each cookie as a tab-separated line:
///
/// ```text
/// domain  include_subdomains  path  secure  expiry  name  value
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cookie {
    /// The domain that the cookie is valid for (e.g. `.youtube.com`).
    pub domain: String,
    /// Whether the cookie is shared with all subdomains of [`domain`](Self::domain).
    pub include_subdomains: bool,
    /// The path on which the cookie is valid.
    pub path: String,
    /// Whether the cookie should only be sent over HTTPS.
    pub secure: bool,
    /// The Unix timestamp (in seconds) at which the cookie expires.
    /// A value of `0` indicates a session cookie.
    pub expiry: i64,
    /// The name of the cookie.
    pub name: String,
    /// The value of the cookie.
    pub value: String,
}

impl Cookie {
    /// Parse a single Netscape cookie line (without the trailing newline).
    ///
    /// `line` is the 1-based line number, used only for error reporting.
    pub fn parse(line: &str, line_no: usize) -> Result<Self> {
        let fields = line.split('\t');
        let found = fields.clone().count();
        if found != FIELD_COUNT {
            return Err(Error::InvalidFieldCount {
                line: line_no,
                expected: FIELD_COUNT,
                found,
            });
        }

        let mut fields = fields;
        // Safe: the field count was verified above.
        let domain = fields.next().expect("field count verified");
        let include_subdomains = parse_bool(fields.next().expect("field count verified"), line_no)?;
        let path = fields.next().expect("field count verified");
        let secure = parse_bool(fields.next().expect("field count verified"), line_no)?;
        let expiry = parse_expiry(fields.next().expect("field count verified"), line_no)?;
        let name = fields.next().expect("field count verified");
        let value = fields.next().expect("field count verified");

        Ok(Self {
            domain: domain.to_owned(),
            include_subdomains,
            path: path.to_owned(),
            secure,
            expiry,
            name: name.to_owned(),
            value: value.to_owned(),
        })
    }

    /// Serialize this cookie back into a single Netscape cookie-file line.
    pub fn to_cookie_line(&self) -> String {
        format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{}",
            self.domain,
            bool_str(self.include_subdomains),
            self.path,
            bool_str(self.secure),
            self.expiry,
            self.name,
            self.value,
        )
    }
}

impl fmt::Display for Cookie {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} <{}={}> {} [secure={}, subdomains={}, expires={}]",
            self.domain,
            self.name,
            self.value,
            self.path,
            self.secure,
            self.include_subdomains,
            self.expiry,
        )
    }
}

/// Parse a `TRUE`/`FALSE` column into a `bool`.
fn parse_bool(raw: &str, line: usize) -> Result<bool> {
    match raw {
        "TRUE" => Ok(true),
        "FALSE" => Ok(false),
        other => Err(Error::InvalidBoolean {
            line,
            value: other.to_owned(),
        }),
    }
}

/// Parse the expiry column as a Unix timestamp.
fn parse_expiry(raw: &str, line: usize) -> Result<i64> {
    raw.trim()
        .parse::<i64>()
        .map_err(|_| Error::InvalidExpiry {
            line,
            value: raw.to_owned(),
        })
}

/// Render a boolean as the uppercase token used by the file format.
fn bool_str(value: bool) -> &'static str {
    if value {
        "TRUE"
    } else {
        "FALSE"
    }
}
