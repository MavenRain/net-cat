//! `fetch` -- the high-level entry point.

use crate::error::Error;
use crate::request::Request;
use crate::response::Response;
use crate::transport;

/// Execute `request` and return the parsed response.
///
/// # Errors
///
/// See [`Error`].  In particular, `https://` URLs return
/// [`Error::UnsupportedScheme`] in v0.
pub fn fetch(request: &Request) -> Result<Response, Error> {
    transport::exchange(request)
}
