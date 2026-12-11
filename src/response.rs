use http::{StatusCode, header::CONTENT_TYPE};
use serde::Serialize;
use serde_json::Value;

/// Enables a [JSend](https://github.com/omniti-labs/jsend) response body to be
/// serialised and paired with an HTTP [StatusCode], producing a complete
/// [`http::Response`].
pub trait IntoResponse {
    /// Serialises this response to JSON and wraps it in an [`http::Response`].
    ///
    /// This serialises `self` to a JSON byte vector and builds an http
    /// response using the `http_status` this response was constructed with.
    /// The `Content-Type` header is set to `application/json` so callers
    /// reading the raw `http::Response` know how to interpret the body.
    ///
    /// The
    /// [JSend specification](https://github.com/omniti-labs/jsend#whither-http)
    /// advises pairing a JSend response body with whatever HTTP status code is
    /// most appropriate to it; this method carries out that pairing.
    fn into_response(self) -> Result<http::Response<Vec<u8>>, serde_json::Error>
    where
        Self: Serialize + Sized,
    {
        let status = self.http_status();
        let body = serde_json::to_vec(&self)?;

        Ok(http::Response::builder()
            .status(status)
            .header(CONTENT_TYPE, "application/json")
            .body(body)
            .expect("status code and header value are always valid"))
    }

    /// Returns the HTTP status code this response should be served with, as
    /// given at construction time.
    fn http_status(&self) -> StatusCode;
}

/// A [JSend](https://github.com/omniti-labs/jsend) response body, paired with
/// the HTTP [StatusCode] it should be served with.
#[derive(Debug, Serialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Response<T = Value> {
    /// [JSend success](https://github.com/omniti-labs/jsend#success) response.
    Success {
        /// The data returned by the call, serialised as `null` when `None`.
        data: Option<T>,
        /// The HTTP status code this response should be served with.
        #[serde(skip)]
        http_status: StatusCode,
    },
    /// [JSend fail](https://github.com/omniti-labs/jsend#fail) response.
    Fail {
        /// A JSON object describing what went wrong, typically validation
        /// errors keyed by the offending field name.
        data: Value,
        /// The HTTP status code this response should be served with.
        #[serde(skip)]
        http_status: StatusCode,
    },
    /// [JSend error](https://github.com/omniti-labs/jsend#error) response.
    Error {
        /// A user-readable message explaining what went wrong.
        message: String,
        /// A numeric error code, omitted from serialisation when `None`.
        #[serde(skip_serializing_if = "Option::is_none")]
        code: Option<usize>,
        /// Extra information about the error, omitted from serialisation when
        /// `None`.
        #[serde(skip_serializing_if = "Option::is_none")]
        data: Option<Value>,
        /// The HTTP status code this response should be served with.
        #[serde(skip)]
        http_status: StatusCode,
    },
}

impl<T> Response<T> {
    /// Returns the JSend [Status] of this response, as determined by its
    /// variant.
    pub fn jsend_status(&self) -> Status {
        match self {
            Response::Success { .. } => Status::Success,
            Response::Fail { .. } => Status::Fail,
            Response::Error { .. } => Status::Error,
        }
    }
}

impl<T: Serialize> IntoResponse for Response<T> {
    fn http_status(&self) -> StatusCode {
        match self {
            Response::Success { http_status, .. }
            | Response::Fail { http_status, .. }
            | Response::Error { http_status, .. } => *http_status,
        }
    }
}

/// The status discriminator of a JSend response body, indicating whether the
/// call was a Success, Fail, or Error.
#[derive(Debug, PartialEq)]
pub enum Status {
    /// Indicates a [JSend](https://github.com/omniti-labs/jsend#success)
    /// success response.
    Success,
    /// Indicates a [JSend](https://github.com/omniti-labs/jsend#fail)
    /// fail response.
    Fail,
    /// Indicates a [JSend](https://github.com/omniti-labs/jsend#error)
    /// error response.
    Error,
}

#[doc(hidden)]
#[macro_export]
macro_rules! __opt {
    () => {
        ::core::option::Option::None
    };
    ($value:expr) => {
        ::core::option::Option::Some($value)
    };
}
