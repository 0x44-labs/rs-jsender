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
    use http::StatusCode;
    use serde::{Deserialize, Serialize};
    use serde_json::{Value, from_slice};

    use crate::{IntoHttpResponse, Response, Status};

    const MESSAGE: &str = "playback service unreachable";
    const CODE: i64 = 67;

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Diagnostics {
        service: String,
        trace_id: String,
    }

    fn sample_data() -> Diagnostics {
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
    fn includes_status_and_fields() {
        let response: Response<Diagnostics> = error!(
            StatusCode::INTERNAL_SERVER_ERROR,
            MESSAGE,
            code = CODE,
            data = sample_data(),
        );
        let body = to_json(response);

        // Error response must report an "error" status
        assert_eq!(body["status"], "error");

        // Error response must carry the provided fields verbatim
        assert_eq!(body["message"], MESSAGE);
        assert_eq!(body["code"], CODE);
        assert_eq!(body["data"]["trace_id"], "42736");
    }

    #[test]
    fn omits_absent_code_and_data() {
        let response: Response =
            error!(StatusCode::INTERNAL_SERVER_ERROR, MESSAGE);
        let body = to_json(response);

        // Optional keys that were not provided must be omitted
        assert!(body.get("code").is_none());
        assert!(body.get("data").is_none());
    }

    #[test]
    fn status_is_error() {
        let response: Response<Diagnostics> = error!(
            StatusCode::INTERNAL_SERVER_ERROR,
            MESSAGE,
            data = sample_data(),
        );

        // JSend status must match the Error variant
        assert_eq!(response.jsend_status(), Status::Error);
    }

    #[test]
    fn from_response_restores_fields() {
        let sent: Response<Diagnostics> = error!(
            StatusCode::INTERNAL_SERVER_ERROR,
            MESSAGE,
            code = CODE,
            data = sample_data(),
        );
        let http_response = sent
            .into_http_response()
            .expect("serialisation should succeed");
        let received = Response::<Diagnostics>::try_from(http_response)
            .expect("deserialisation should succeed");

        // Must restore the fields and HTTP status
        assert_eq!(received.message().map(String::as_str), Some(MESSAGE));
        assert_eq!(received.code(), Some(CODE));
        assert_eq!(received.data(), Some(&sample_data()));
        assert_eq!(
            received.http_status(),
            Some(StatusCode::INTERNAL_SERVER_ERROR)
        );
    }

    #[test]
    fn http_status_carries_through() {
        let response: Response<Diagnostics> = error!(
            StatusCode::INTERNAL_SERVER_ERROR,
            MESSAGE,
            data = sample_data(),
        );

        // HTTP status must carry into http::Response
        let http_response = response
            .into_http_response()
            .expect("serialisation should succeed");
        assert_eq!(http_response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn accessors_return_their_own_field() {
        let response: Response<Diagnostics> = error!(
            StatusCode::INTERNAL_SERVER_ERROR,
            MESSAGE,
            code = CODE,
            data = sample_data(),
        );

        // Must return the values the response was constructed with
        assert_eq!(response.message().map(String::as_str), Some(MESSAGE));
        assert_eq!(response.code(), Some(CODE));
        assert_eq!(response.data(), Some(&sample_data()));
    }

    #[test]
    fn accessors_return_none_when_absent() {
        let response: Response =
            error!(StatusCode::INTERNAL_SERVER_ERROR, MESSAGE);

        // Variant must hold None when constructed without code or data
        assert_eq!(response.code(), None);
        assert_eq!(response.data(), None);
    }
}
