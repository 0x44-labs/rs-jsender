/// Builds a [JSend](https://github.com/omniti-labs/jsend#error)
/// error [response](crate::Response::Error).
///
/// An `error` response means a server-side failure has occurred. The `status`
/// field is always serialised as **error**, and the `message` field is always
/// present. The `code` and `data` fields are optional.
///
/// The `http_status` argument, always given first, is the HTTP status code
/// this response will be paired with when passed to
/// [into_response](crate::IntoResponse::into_response). The specification
/// does not prescribe one, but a **`5xx`** code is typical for an error
/// response.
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
            http_status: $http_status,
        }
    };
}

#[cfg(test)]
mod tests {
    use http::StatusCode;
    use serde::Serialize;
    use serde_json::{Value, from_slice, json};

    use crate::{IntoResponse, Response, Status};

    fn to_json<R: IntoResponse + Serialize>(response: R) -> Value {
        let http_response = response
            .into_response()
            .expect("serialisation should succeed");
        from_slice(http_response.body()).expect("body should be valid JSON")
    }

    #[test]
    fn requires_only_message() {
        let response: Response = error!(
            StatusCode::INTERNAL_SERVER_ERROR,
            "playback service unreachable",
        );
        let body = to_json(response);

        // Error response must report an "error" status
        assert_eq!(body["status"], "error");

        // Error response must carry the provided message verbatim
        assert_eq!(body["message"], "playback service unreachable");

        // Error response must omit optional keys that were not provided
        assert!(body.get("code").is_none());
        assert!(body.get("data").is_none());
    }

    #[test]
    fn includes_code_when_present() {
        let response: Response =
            error!(StatusCode::TOO_MANY_REQUESTS, "rate limited", code = 67);

        // Code must be included in the error response when provided
        assert_eq!(to_json(response)["code"], 67);
    }

    #[test]
    fn includes_data_when_present() {
        let response: Response = error!(
            StatusCode::BAD_GATEWAY,
            "upstream failure",
            data = json!({"service": "playback_api", "trace_id": "42736"})
        );

        // Data must be included in the error response when provided
        assert_eq!(to_json(response)["data"]["trace_id"], "42736");
    }

    #[test]
    fn status_is_error() {
        let response: Response = error!(
            StatusCode::INTERNAL_SERVER_ERROR,
            "playback service unreachable",
        );

        // JSend status must match the Error variant
        assert_eq!(response.jsend_status(), Status::Error);
    }

    #[test]
    fn http_status_carries_through() {
        let response: Response = error!(
            StatusCode::INTERNAL_SERVER_ERROR,
            "playback service unreachable",
        );

        // HTTP status must carry into http::Response
        let http_response = response
            .into_response()
            .expect("serialisation should succeed");
        assert_eq!(http_response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[test]
    fn message_holds_constructed_value() {
        let response: Response = error!(
            StatusCode::INTERNAL_SERVER_ERROR,
            "playback service unreachable",
        );

        // Variant must hold the constructed error message
        let message = match response {
            Response::Error { message, .. } => message,
            _ => unreachable!(),
        };
        assert_eq!(message, "playback service unreachable");
    }

    #[test]
    fn code_holds_constructed_value() {
        let response: Response =
            error!(StatusCode::TOO_MANY_REQUESTS, "rate limited", code = 67);

        // Variant must hold the constructed error code
        let code = match response {
            Response::Error { code, .. } => code,
            _ => unreachable!(),
        };
        assert_eq!(code, Some(67));
    }

    #[test]
    fn code_holds_none_when_absent() {
        let response: Response = error!(
            StatusCode::INTERNAL_SERVER_ERROR,
            "playback service unreachable",
        );

        // Variant must hold None when constructed without a code
        let code = match response {
            Response::Error { code, .. } => code,
            _ => unreachable!(),
        };
        assert_eq!(code, None);
    }

    #[test]
    fn data_holds_constructed_value() {
        let response: Response = error!(
            StatusCode::BAD_GATEWAY,
            "upstream failure",
            data = json!({"service": "playback_api", "trace_id": "42736"}),
        );

        // Variant must hold the data the response was constructed with
        let data = match response {
            Response::Error { data, .. } => data,
            _ => unreachable!(),
        };
        assert_eq!(
            data,
            Some(json!({"service": "playback_api", "trace_id": "42736"}))
        );
    }

    #[test]
    fn data_holds_none_when_absent() {
        let response: Response = error!(
            StatusCode::INTERNAL_SERVER_ERROR,
            "playback service unreachable",
        );

        // Variant must hold None when constructed without data
        let data = match response {
            Response::Error { data, .. } => data,
            _ => unreachable!(),
        };
        assert_eq!(data, None);
    }
}
