//! Integration with the [`reqwest`] HTTP client's cookie store.
//!
//! This module is only compiled when the `reqwest` feature is enabled. It lets
//! you push the cookies in a [`CookieJar`] into a [`reqwest::cookie::Jar`] so
//! that a `reqwest::Client` can send them automatically on matching requests.

use crate::CookieJar;

impl CookieJar {
    /// Populate an existing [`reqwest::cookie::Jar`] with every cookie in this
    /// jar.
    ///
    /// The leading dot on a cookie's domain (e.g. `.youtube.com`) is stripped
    /// when building the URL host, and a secure cookie is attached to an
    /// `https` origin (otherwise `http`). The cookie is recorded with its
    /// `Path` and `Domain` attributes so reqwest sends it to the right host.
    ///
    /// This is useful to attach parsed cookies to a client built from a
    /// `reqwest::Client::builder().cookie_store(true)`, for example:
    ///
    /// ```no_run
    /// # #[cfg(feature = "reqwest")]
    /// # fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// use serde_cookie::CookieJar;
    ///
    /// let parsed = CookieJar::from_path("cookies.txt")?;
    /// let jar = reqwest::cookie::Jar::default();
    /// parsed.add_to_reqwest_jar(&jar);
    ///
    /// let client = reqwest::Client::builder()
    ///     .cookie_provider(std::sync::Arc::new(jar))
    ///     .cookie_store(true)
    ///     .build()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn add_to_reqwest_jar(&self, jar: &reqwest::cookie::Jar) {
        for cookie in self.iter() {
            // The URL host must not include the leading dot of the cookie domain.
            let host = cookie.domain.trim_start_matches('.');
            let scheme = if cookie.secure { "https" } else { "http" };
            let Some(url) = format!("{scheme}://{host}").parse::<reqwest::Url>().ok() else {
                continue;
            };

            let mut cookie_str = format!(
                "{}={}; Path={}; Domain={}",
                cookie.name, cookie.value, cookie.path, cookie.domain
            );
            if cookie.secure {
                cookie_str.push_str("; Secure");
            }
            jar.add_cookie_str(&cookie_str, &url);
        }
    }

    /// Create a fresh [`reqwest::cookie::Jar`] and populate it with every
    /// cookie in this jar.
    ///
    /// Equivalent to building a default jar and calling
    /// [`add_to_reqwest_jar`](Self::add_to_reqwest_jar).
    pub fn to_reqwest_jar(&self) -> reqwest::cookie::Jar {
        let jar = reqwest::cookie::Jar::default();
        self.add_to_reqwest_jar(&jar);
        jar
    }
}
