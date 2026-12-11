use serde_json::Value;

/// Builds a [JSend](https://github.com/omniti-labs/jsend#fail)
/// fail [response](crate::Response::Fail).
///
/// A `fail` response means the call was rejected due to invalid data or call
/// conditions. The `status` field is always serialised as **“fail”**, and the
/// data field is always present.
///
/// The `http_status` argument, always given first, is the HTTP status code
/// this response will be paired with when passed to
/// [into_response](crate::IntoResponse::into_response). The specification
/// does not prescribe one, but a **`4xx`** code is typical for a fail
/// response.
///
/// Pass the key/value pairs describing what went wrong (typically validation
/// errors keyed by the offending field name) after the HTTP status, building
/// `data` as a JSON object from each pair. An empty iterator produces
/// `data: {}`, never omitting the key.
#[macro_export]
macro_rules! fail {
    ($http_status:expr, $data:expr $(,)?) => {
        $crate::Response::Fail {
            data: $crate::__fail_data($data),
            http_status: $http_status,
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
    fn builds_data_object_from_pairs() {
        let response: Response = fail!(
            StatusCode::UNPROCESSABLE_ENTITY,
            [("title", "is required"), ("duration", "must be positive")],
        );
        let body = to_json(response);

        // Fail response must report a "fail" status
        assert_eq!(body["status"], "fail");

        // Fail response must expose each provided pair under data
        assert_eq!(body["data"]["title"], "is required");
    }

    #[test]
    fn accepts_non_string_values() {
        let response: Response =
            fail!(StatusCode::UNPROCESSABLE_ENTITY, [("duration", json!(-5))],);
        let body = to_json(response);

        // Non-string values must be preserved as their original JSON type
        assert_eq!(body["data"]["duration"], -5);
    }

    #[test]
    fn no_entries_serialises_empty_object() {
        let response: Response =
            fail!(StatusCode::BAD_REQUEST, Vec::<(&str, &str)>::new());

        // An empty pair list must still produce a data object
        assert_eq!(to_json(response)["data"], json!({}));
    }

    #[test]
    fn status_is_fail() {
        let response: Response = fail!(
            StatusCode::UNPROCESSABLE_ENTITY,
            [("title", "is required"), ("duration", "must be positive")],
        );

        // JSend status must match the Fail variant
        assert_eq!(response.jsend_status(), Status::Fail);
    }

    #[test]
    fn http_status_carries_through() {
        let response: Response = fail!(
            StatusCode::UNPROCESSABLE_ENTITY,
            [("title", "is required"), ("duration", "must be positive")],
        );

        // HTTP status must carry into http::Response
        let http_response = response
            .into_response()
            .expect("serialisation should succeed");
        assert_eq!(http_response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[test]
    fn data_holds_constructed_value() {
        let response: Response = fail!(
            StatusCode::UNPROCESSABLE_ENTITY,
            [("title", "is required"), ("duration", "must be positive")],
        );

        // Variant must hold the data built from the pairs
        let data = match response {
            Response::Fail { data, .. } => data,
            _ => unreachable!(),
        };
        assert_eq!(
            data,
            json!({"title": "is required", "duration": "must be positive"})
        );
    }
}
