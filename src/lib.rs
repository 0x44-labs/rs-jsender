#![doc = include_str!("../README.md")]
//! # Example
//! ```
//! use http::StatusCode;
//! use jsender::{IntoHttpResponse, Response, Status};
//! use serde::Serialize;
//!
//! #[derive(Debug, Clone, Serialize, PartialEq)]
//! struct Song {
//!     title: String,
//!     album: String,
//!     writers: Vec<String>,
//!     duration: u32,
//! }
//!
//! #[derive(Serialize)]
//! struct Overload {
//!     service: String,
//!     active_streams: u32,
//!     stream_limit: u32,
//!     retry_after_secs: u64,
//!     trace_id: String,
//! }
//!
//! fn main() {
//!     // Success response paired with a 200 HTTP status
//!     let song = Song {
//!         title: "Touch".into(),
//!         album: "Random Access Memories".into(),
//!         writers: vec!["Daft Punk".into(), "Julian Casablancas".into()],
//!         duration: 499,
//!     };
//!     let success = jsender::success!(StatusCode::OK, song.clone());
//!
//!     // Fail response with key/value pairs, paired with a 422 HTTP status
//!     let fail: Response = jsender::fail!(
//!         StatusCode::UNPROCESSABLE_ENTITY,
//!         [("title", "is required"), ("duration", "must be positive")]
//!     );
//!
//!     // Error response paired with a 503 HTTP status
//!     let error: Response<Overload> = jsender::error!(
//!         StatusCode::SERVICE_UNAVAILABLE,
//!         "playback service overloaded",
//!         code = 42,
//!         data = Overload {
//!             service: "playback_api".into(),
//!             active_streams: 10_000,
//!             stream_limit: 10_000,
//!             retry_after_secs: 30,
//!             trace_id: "42736".into(),
//!         },
//!     );
//!
//!     // Each response reports the JSend status of its variant
//!     assert_eq!(success.jsend_status(), Status::Success);
//!     assert_eq!(fail.jsend_status(), Status::Fail);
//!     assert_eq!(error.jsend_status(), Status::Error);
//!
//!     // Response fields are available through accessors
//!     assert_eq!(success.data(), Some(&song));
//!     assert_eq!(success.http_status(), Some(StatusCode::OK));
//!
//!     // All HTTP status codes carry through to the http::Response
//!     let success = success
//!         .into_http_response()
//!         .expect("serialisation should succeed");
//!     assert_eq!(success.status(), StatusCode::OK);
//!
//!     let fail = fail
//!         .into_http_response()
//!         .expect("serialisation should succeed");
//!     assert_eq!(fail.status(), StatusCode::UNPROCESSABLE_ENTITY);
//!
//!     let error = error
//!         .into_http_response()
//!         .expect("serialisation should succeed");
//!     assert_eq!(error.status(), StatusCode::SERVICE_UNAVAILABLE);
//! }
//! ```
mod errors;
mod macros;
mod response;

pub use crate::errors::ResponseError;
#[doc(hidden)]
pub use crate::macros::__fail_data;
pub use crate::response::{IntoHttpResponse, Response, Status};
