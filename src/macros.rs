use serde_json::Value;

/// Builds a [JSend](https://github.com/omniti-labs/jsend#success)
/// success [response](crate::Response::Success).
///
/// A `success` response means the call completed without error. The `status`
/// field is always serialised as **"success"**, and the `data` field is always
/// present as the wrapper for whatever the call returns.
///
/// The `http_status` argument, always given first, is the HTTP status code
/// this response should be delivered with. The specification does not
/// prescribe one, but a **`2xx`** code is typical for a success response.
///
/// Pass the data to return in the response body after the HTTP status, or
/// leave it out when there is nothing to return, such as after a delete.
/// Passing data serialises it as the wrapped value under the `data` key, and
/// leaving it out serialises as `data: null`, never omitting the key.
#[macro_export]
macro_rules! success {
    ($http_status:expr $(, $data:expr)? $(,)?) => {
        $crate::Response::Success {
            data: $crate::__opt!($($data)?),
            http_status: ::core::option::Option::Some($http_status),
        }
    };
}

/// Builds a [JSend](https://github.com/omniti-labs/jsend#fail)
/// fail [response](crate::Response::Fail).
///
/// A `fail` response means the call was rejected due to invalid data or call
/// conditions. The `status` field is always serialised as **“fail”**, and the
/// data field is always present.
///
/// The `http_status` argument, always given first, is the HTTP status code
/// this response should be delivered with. The specification does not
/// prescribe one, but a **`4xx`** code is typical for a fail response.
///
/// Pass what went wrong (typically validation errors keyed by the offending
/// field name) after the HTTP status, either as key/value pairs, building
/// `data` as a JSON object from each pair, or as `data = ...`, supplying the
/// `data` value directly. An empty iterator of pairs produces `data: {}`,
/// never omitting the key.
#[macro_export]
macro_rules! fail {
    ($http_status:expr, data = $data:expr $(,)?) => {
        $crate::Response::Fail {
            data: ::core::convert::Into::into($data),
            http_status: ::core::option::Option::Some($http_status),
        }
    };
    ($http_status:expr, $data:expr $(,)?) => {
        $crate::Response::Fail {
            data: $crate::__fail_data($data),
            http_status: ::core::option::Option::Some($http_status),
        }
    };
}

#[doc(hidden)]
pub fn __fail_data<I, K, V>(data: I) -> Value
where
    I: IntoIterator<Item = (K, V)>,
    K: Into<String>,
    V: Into<Value>,
{
    Value::Object(
        data.into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect(),
    )
}

/// Builds a [JSend](https://github.com/omniti-labs/jsend#error)
/// error [response](crate::Response::Error).
///
/// An `error` response means a server-side failure has occurred. The `status`
/// field is always serialised as **error**, and the `message` field is always
/// present. The `code` and `data` fields are optional.
///
/// The `http_status` argument, always given first, is the HTTP status code
/// this response should be delivered with. The specification does not
/// prescribe one, but a **`5xx`** code is typical for an error response.
///
/// Pass the `message` after the HTTP status as a meaningful user-readable
/// message explaining what went wrong. It can be followed by `code = ...`,
/// a numeric error code, and `data = ...`, a free-form container for extra
/// information about the error (e.g. conditions causing the error, stack
/// trace), in that order. Either can be given alone, and leaving one out
/// omits that key.
#[macro_export]
macro_rules! error {
    (
        $http_status:expr, $message:expr
        $(, code = $code:expr)?
        $(, data = $data:expr)?
        $(,)?
    ) => {
        $crate::Response::Error {
            message: ::core::convert::Into::into($message),
            code: $crate::__opt!($($code)?),
            data: $crate::__opt!($(::core::convert::Into::into($data))?),
            http_status: ::core::option::Option::Some($http_status),
        }
    };
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use http::StatusCode;
    use serde::{Deserialize, Serialize};
    use serde_json::{Value, from_slice, json};

    use crate::{IntoHttpResponse, Response, Status};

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
