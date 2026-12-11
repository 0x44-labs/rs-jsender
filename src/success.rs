/// Builds a [JSend](https://github.com/omniti-labs/jsend#success)
/// success [response](crate::Response::Success).
///
/// A `success` response means the call completed without error. The `status`
/// field is always serialised as **"success"**, and the `data` field is always
/// present as the wrapper for whatever the call returns.
///
/// The `http_status` argument, always given first, is the HTTP status code
/// this response will be paired with when passed to
/// [into_response](crate::IntoResponse::into_response). The specification
/// does not prescribe one, but a **`2xx`** code is typical for a success
/// response.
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
    fn includes_status_and_data() {
        let response = success!(
            StatusCode::OK,
            json!({
                "title": "Touch",
                "album": "Random Access Memories",
                "writers": ["Daft Punk", "Julian Casablancas"],
                "duration": 499
            })
        );
        let body = to_json(response);

        // Success response must report a "success" status
        assert_eq!(body["status"], "success");

        // Success response must carry the provided data verbatim
        assert!(body.get("data").is_some());
        assert_eq!(body["data"]["title"], "Touch");
        assert_eq!(body["data"]["album"], "Random Access Memories");
    }

    #[test]
    fn no_data_serialises_as_null() {
        let response: Response = success!(StatusCode::NO_CONTENT);
        let body = to_json(response);

        // Absent data must serialise as an explicit null
        assert!(body.get("data").is_some());
        assert_eq!(body["data"], Value::Null);
    }

    #[test]
    fn status_is_success() {
        let response = success!(
            StatusCode::OK,
            json!({"title": "Touch", "album": "Random Access Memories",})
        );

        // JSend status must match the Success variant
        assert_eq!(response.jsend_status(), Status::Success);
    }

    #[test]
    fn http_status_carries_through() {
        let response = success!(
            StatusCode::OK,
            json!({"title": "Touch", "album": "Random Access Memories",})
        );

        // HTTP status must carry into http::Response
        let http_response = response
            .into_response()
            .expect("serialisation should succeed");
        assert_eq!(http_response.status(), StatusCode::OK);
    }

    #[test]
    fn data_holds_constructed_value() {
        let response = success!(
            StatusCode::OK,
            json!({"title": "Touch", "album": "Random Access Memories",})
        );

        // Variant must hold the data the response was constructed with
        let data = match response {
            Response::Success { data, .. } => data,
            _ => unreachable!(),
        };
        assert_eq!(
            data,
            Some(json!({"title": "Touch", "album": "Random Access Memories",}))
        );
    }

    #[test]
    fn data_holds_none_when_absent() {
        let response: Response = success!(StatusCode::NO_CONTENT);

        // Variant must hold None when constructed without data
        let data = match response {
            Response::Success { data, .. } => data,
            _ => unreachable!(),
        };
        assert_eq!(data, None);
    }
}
