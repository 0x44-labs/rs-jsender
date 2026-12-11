#![doc = include_str!("../README.md")]
//! # Example
//! ```
//! use http::StatusCode;
//! use jsender::{IntoResponse, Response, Status};
//! use serde_json::json;
//!
//! fn main() {
//!     // Success response paired with a 200 HTTP status
//!     let song_data = json!({
//!         "title": "Touch",
//!         "album": "Random Access Memories",
//!         "writers": ["Daft Punk", "Julian Casablancas"],
//!         "duration": 499
//!     });
//!     let success = jsender::success!(StatusCode::OK, song_data.clone());
//!
//!     // Fail response with key/value pairs, paired with a 422 HTTP status
//!     let fail: Response = jsender::fail!(
//!         StatusCode::UNPROCESSABLE_ENTITY,
//!         [("title", "is required"), ("duration", "must be positive")]
//!     );
//!
//!     // Error response paired with a 503 HTTP status
//!     let error: Response = jsender::error!(
//!         StatusCode::SERVICE_UNAVAILABLE,
//!         "playback service overloaded",
//!         code = 42,
//!         data = json!({"retry_after": 30}),
//!     );
//!
//!     // Each response reports the JSend status of its variant
//!     assert_eq!(success.jsend_status(), Status::Success);
//!     assert_eq!(fail.jsend_status(), Status::Fail);
//!     assert_eq!(error.jsend_status(), Status::Error);
//!
//!     // Response fields are available by destructuring the variant
//!     match &success {
//!         Response::Success { data, http_status } => {
//!             assert_eq!(data, &Some(song_data));
//!             assert_eq!(http_status, &StatusCode::OK)
//!         }
//!         _ => unreachable!(),
//!     }
//!
//!     // All HTTP status codes carry through to the http::Response
//!     for (response, expected) in [
//!         (success, StatusCode::OK),
//!         (fail, StatusCode::UNPROCESSABLE_ENTITY),
//!         (error, StatusCode::SERVICE_UNAVAILABLE),
//!     ] {
//!         let http_response = response
//!             .into_response()
//!             .expect("serialisation should succeed");
//!         assert_eq!(http_response.status(), expected);
//!     }
//! }
//! ```
mod error;
mod fail;
mod response;
mod success;

#[doc(hidden)]
pub use crate::fail::__fail_data;
pub use crate::response::{IntoResponse, Response, Status};
