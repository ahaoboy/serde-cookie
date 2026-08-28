//! # serde-cookie
//!
//! A Rust library for parsing the **Netscape HTTP Cookie File** format
//! (commonly called `cookies.txt`), with first-class [`serde`] support.
//!
//! The format stores one cookie per tab-separated line:
//!
//! ```text
//! domain  include_subdomains  path  secure  expiry  name  value
//! ```
//!
//! Comment lines beginning with `#` and blank lines are preserved as headers.
//!
//! ## Usage
//!
//! ```no_run
//! use serde_cookie::CookieJar;
//!
//! let jar = CookieJar::from_path("cookies.txt")?;
//! println!("parsed {} cookies", jar.len());
//! # Ok::<(), serde_cookie::Error>(())
//! ```
//!
//! The jar can be serialized and deserialized with serde: text mode uses the
//! Netscape format, and JSON mode produces an array of [`Cookie`] objects.
//! The CLI's `json` command demonstrates this.
//!
//! ```no_run
//! # #[cfg(feature = "cli")]
//! # fn demo() -> Result<(), Box<dyn std::error::Error>> {
//! #     use serde_cookie::CookieJar;
//! #     let jar = CookieJar::new();
//! let json = serde_json::to_string(&jar)?;
//! let back: CookieJar = serde_json::from_str(&json)?;
//! #     Ok(())
//! # }
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs, missing_debug_implementations)]

pub mod cookie;
pub mod error;
pub mod jar;

#[cfg(feature = "reqwest")]
pub mod reqwest;

pub use crate::cookie::Cookie;
pub use crate::error::{Error, Result};
pub use crate::jar::CookieJar;
