use http::{StatusCode, header::CONTENT_TYPE};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

/// Enables a [JSend](https://github.com/omniti-labs/jsend) response body to be
/// serialised and paired with an HTTP [StatusCode], producing a complete
/// [http::Response].
pub trait IntoHttpResponse {
    /// Serialises this response as a JSON byte vector wrapped in an
    /// [http::Response].
    ///
    /// The HTTP status is the `http_status` this response was constructed
    /// with. The `Content-Type` header is set to `application/json` so callers
    /// reading the raw `http::Response` know how to interpret the body.
    ///
    /// The
    /// [JSend specification](https://github.com/omniti-labs/jsend#whither-http)
    /// advises pairing a JSend response body with whatever HTTP status code is
    /// most appropriate to it; this method carries out that pairing.
    ///
    /// Returns an error if the HTTP status is unknown or the body cannot be
    /// JSON serialised.
    fn to_http_response(&self) -> Result<http::Response<Vec<u8>>, ResponseError>
    where
        Self: Serialize + Sized,
    {
        let status = self.http_status().ok_or(ResponseError::Status)?;
        let body = serde_json::to_vec(&self)?;

        Ok(http::Response::builder()
            .status(status)
            .header(CONTENT_TYPE, "application/json")
            .body(body)
            .expect("status code and header value are always valid"))
    }

    /// Serialises this response into a JSON byte vector wrapped in an
    /// [http::Response], consuming this response.
    ///
    /// See [IntoHttpResponse::to_http_response].
    fn into_http_response(
        self,
    ) -> Result<http::Response<Vec<u8>>, ResponseError>
    where
        Self: Serialize + Sized,
    {
        self.to_http_response()
    }

    /// Returns the HTTP status code this response should be served with (given
    /// at construction time), or `None` if it is not known.
    fn http_status(&self) -> Option<StatusCode>;
}

/// A [JSend](https://github.com/omniti-labs/jsend) response body, paired with
/// the HTTP [StatusCode] it should be served with.
///
/// `T` is the type of `data` in every variant, and defaults to [Value].
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Response<T = Value> {
    /// [JSend success](https://github.com/omniti-labs/jsend#success) response.
    Success {
        /// The data returned by the call, serialised as `null` when `None`.
        #[serde(deserialize_with = "Option::deserialize")]
        data: Option<T>,
        /// The HTTP status code this response should be served with, if known.
        #[serde(skip)]
        http_status: Option<StatusCode>,
    },
    /// [JSend fail](https://github.com/omniti-labs/jsend#fail) response.
    Fail {
        /// Details of what went wrong, such as validation errors keyed by
        /// the offending field name.
        data: T,
        /// The HTTP status code this response should be served with, if known.
        #[serde(skip)]
        http_status: Option<StatusCode>,
    },
    /// [JSend error](https://github.com/omniti-labs/jsend#error) response.
    Error {
        /// A user-readable message explaining what went wrong.
        message: String,
        /// A numeric error code, omitted from serialisation when `None`.
        #[serde(skip_serializing_if = "Option::is_none")]
        code: Option<i64>,
        /// Extra information about the error, omitted from serialisation when
        /// `None`.
        #[serde(skip_serializing_if = "Option::is_none")]
        data: Option<T>,
        /// The HTTP status code this response should be served with, if known.
        #[serde(skip)]
        http_status: Option<StatusCode>,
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

    /// Returns a reference to the data of a response, if present.
    pub const fn data(&self) -> Option<&T> {
        match self {
            Response::Success { data, .. } => data.as_ref(),
            Response::Fail { data, .. } => Some(data),
            Response::Error { data, .. } => data.as_ref(),
        }
    }

    /// Returns a reference to the message, if this response is an
    /// [error](Response::Error) response.
    pub const fn message(&self) -> Option<&String> {
        match self {
            Response::Error { message, .. } => Some(message),
            _ => None,
        }
    }

    /// Returns a reference to the code, if this response is an
    /// [error](Response::Error) response, and if present.
    pub const fn code(&self) -> Option<i64> {
        match self {
            Response::Error { code, .. } => *code,
            _ => None,
        }
    }
}

impl<T: Serialize> IntoHttpResponse for Response<T> {
    fn http_status(&self) -> Option<StatusCode> {
        match self {
            Response::Success { http_status, .. }
            | Response::Fail { http_status, .. }
            | Response::Error { http_status, .. } => *http_status,
        }
    }
}

impl<T: DeserializeOwned> TryFrom<http::Response<Vec<u8>>> for Response<T> {
    type Error = ResponseError;

    /// Parses an [http::Response] into a
    /// [JSend](https://github.com/omniti-labs/jsend) [Response].
    ///
    /// The JSON body of `value` is deserialised, and `http_status` is taken
    /// from its status code.
    ///
    /// Returns a error if the `value` body cannot be parsed.
    fn try_from(value: http::Response<Vec<u8>>) -> Result<Self, ResponseError> {
        let mut body: Self = serde_json::from_slice(value.body())?;
        match &mut body {
            Response::Success { http_status, .. }
            | Response::Fail { http_status, .. }
            | Response::Error { http_status, .. } => {
                *http_status = Some(value.status())
            }
        }
        Ok(body)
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

#[derive(Debug)]
pub enum ResponseError {
    /// Response HTTP status unknown.
    Status,

    /// Failed to JSON serialise response body.
    Serialise(serde_json::Error),
}

impl std::fmt::Display for ResponseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let msg = match self {
            Self::Status => "response HTTP status unknown",
            Self::Serialise(e) => return core::fmt::Display::fmt(e, f),
        };
        f.write_str(msg)
    }
}

impl std::error::Error for ResponseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Serialise(e) => Some(e),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for ResponseError {
    fn from(value: serde_json::Error) -> Self {
        Self::Serialise(value)
    }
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
