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

/// A JSend response body, paired with the HTTP [StatusCode] it should be
/// served with.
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

    /// Parses an [http::Response] into a JSend response.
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

/// JSend to [http] response serialisation errors.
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

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use http::StatusCode;
    use serde::{Deserialize, Serialize};
    use serde_json::{Value, from_slice, json};

    use crate::{IntoHttpResponse, Response, Status, error, fail, success};

    const ERROR_MESSAGE: &str = "playback service unreachable";
    const ERROR_CODE: i64 = 67;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Song {
        title: String,
        album: String,
        writers: Vec<String>,
        duration: u32,
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Diagnostics {
        service: String,
        trace_id: String,
    }

    fn success_data() -> Song {
        Song {
            title: "Touch".into(),
            album: "Random Access Memories".into(),
            writers: vec!["Daft Punk".into(), "Julian Casablancas".into()],
            duration: 499,
        }
    }

    fn fail_data() -> HashMap<&'static str, &'static str> {
        HashMap::from([
            ("title", "is required"),
            ("duration", "must be positive"),
        ])
    }

    fn error_data() -> Diagnostics {
        Diagnostics {
            service: "playback_api".into(),
            trace_id: "42736".into(),
        }
    }

    fn to_json<R: IntoHttpResponse + Serialize>(response: R) -> Value {
        let http_response = response
            .into_http_response()
            .expect("serialisation should succeed");
        from_slice(http_response.body()).expect("body should be valid JSON")
    }

    #[test]
    fn success_includes_status_and_data() {
        let response = success!(StatusCode::OK, success_data());
        let body = to_json(response);

        // Success response must report a "success" status
        assert_eq!(body["status"], "success");

        // Success response must carry the provided data verbatim
        assert!(body.get("data").is_some());
        assert_eq!(body["data"]["title"], "Touch");
        assert_eq!(body["data"]["album"], "Random Access Memories");
    }

    #[test]
    fn success_no_data_serialises_as_null() {
        let response: Response = success!(StatusCode::NO_CONTENT);

        // Variant must hold None when constructed without data
        assert_eq!(response.data(), None);

        // Success responses never have a message or code
        assert_eq!(response.message(), None);
        assert_eq!(response.code(), None);

        let body = to_json(response);

        // Absent data must serialise as an explicit null
        assert!(body.get("data").is_some());
        assert_eq!(body["data"], Value::Null);
    }

    #[test]
    fn success_try_from_restores_fields() {
        let sent = success!(StatusCode::CREATED, success_data());
        let http_response = sent
            .into_http_response()
            .expect("serialisation should succeed");
        let received = Response::<Song>::try_from(http_response)
            .expect("deserialisation should succeed");

        // Must restore the variant, data, and HTTP status
        assert_eq!(received.jsend_status(), Status::Success);
        assert_eq!(received.data(), Some(&success_data()));
        assert_eq!(received.http_status(), Some(StatusCode::CREATED));
    }

    #[test]
    fn success_try_from_rejects_missing_data() {
        let body = br#"{"status":"success"}"#.to_vec();
        let result: Result<Response, _> =
            Response::try_from(http::Response::new(body));

        // Success response must have a data key
        assert!(result.is_err());
    }

    #[test]
    fn fail_builds_data_object_from_pairs() {
        let response: Response =
            fail!(StatusCode::UNPROCESSABLE_ENTITY, fail_data());
        let body = to_json(response);

        // Fail response must report a "fail" status
        assert_eq!(body["status"], "fail");

        // Fail response must expose each provided pair under data
        assert_eq!(body["data"]["title"], "is required");
    }

    #[test]
    fn fail_accepts_data_directly() {
        let response: Response =
            fail!(StatusCode::UNPROCESSABLE_ENTITY, data = "quota exceeded");

        // Data supplied directly must not be wrapped in an object
        assert_eq!(response.data(), Some(&json!("quota exceeded")));
    }

    #[test]
    fn fail_no_entries_serialises_empty_object() {
        let response: Response =
            fail!(StatusCode::BAD_REQUEST, Vec::<(&str, &str)>::new());

        // An empty pair list must still produce a data object
        assert_eq!(to_json(response)["data"], json!({}));
    }

    #[test]
    fn fail_try_from_restores_fields() {
        let sent: Response =
            fail!(StatusCode::UNPROCESSABLE_ENTITY, fail_data());
        let http_response = sent
            .into_http_response()
            .expect("serialisation should succeed");
        let received: Response = Response::try_from(http_response)
            .expect("deserialisation should succeed");

        // Must restore the variant, data, and HTTP status
        assert_eq!(received.jsend_status(), Status::Fail);
        assert_eq!(received.data(), Some(&json!(fail_data())));
        assert_eq!(
            received.http_status(),
            Some(StatusCode::UNPROCESSABLE_ENTITY)
        );
    }

    #[test]
    fn error_includes_status_and_fields() {
        let response: Response<Diagnostics> = error!(
            StatusCode::INTERNAL_SERVER_ERROR,
            ERROR_MESSAGE,
            code = ERROR_CODE,
            data = error_data(),
        );

        // JSend status must match the Error variant
        assert_eq!(response.jsend_status(), Status::Error);

        let body = to_json(response);

        // Error response must report an "error" status
        assert_eq!(body["status"], "error");

        // Error response must carry the provided fields verbatim
        assert_eq!(body["message"], ERROR_MESSAGE);
        assert_eq!(body["code"], ERROR_CODE);
        assert_eq!(body["data"]["trace_id"], "42736");
    }

    #[test]
    fn error_omits_absent_code_and_data() {
        let response: Response =
            error!(StatusCode::INTERNAL_SERVER_ERROR, ERROR_MESSAGE);
        let body = to_json(response);

        // Optional keys that were not provided must be omitted
        assert!(body.get("code").is_none());
        assert!(body.get("data").is_none());
    }

    #[test]
    fn error_try_from_restores_fields() {
        let sent: Response<Diagnostics> = error!(
            StatusCode::INTERNAL_SERVER_ERROR,
            ERROR_MESSAGE,
            code = ERROR_CODE,
            data = error_data(),
        );
        let http_response = sent
            .into_http_response()
            .expect("serialisation should succeed");
        let received = Response::<Diagnostics>::try_from(http_response)
            .expect("deserialisation should succeed");

        // Must restore the fields and HTTP status
        assert_eq!(received.message().map(String::as_str), Some(ERROR_MESSAGE));
        assert_eq!(received.code(), Some(ERROR_CODE));
        assert_eq!(received.data(), Some(&error_data()));
        assert_eq!(
            received.http_status(),
            Some(StatusCode::INTERNAL_SERVER_ERROR)
        );
    }
}
