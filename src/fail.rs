use serde_json::Value;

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

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use http::StatusCode;
    use serde::Serialize;
    use serde_json::{Value, from_slice, json};

    use crate::{IntoHttpResponse, Response, Status};

    fn sample_data() -> HashMap<&'static str, &'static str> {
        HashMap::from([
            ("title", "is required"),
            ("duration", "must be positive"),
        ])
    }

    fn to_json<R: IntoHttpResponse + Serialize>(response: R) -> Value {
        let http_response = response
            .into_http_response()
            .expect("serialisation should succeed");
        from_slice(http_response.body()).expect("body should be valid JSON")
    }

    #[test]
    fn builds_data_object_from_pairs() {
        let response: Response =
            fail!(StatusCode::UNPROCESSABLE_ENTITY, sample_data());
        let body = to_json(response);

        // Fail response must report a "fail" status
        assert_eq!(body["status"], "fail");

        // Fail response must expose each provided pair under data
        assert_eq!(body["data"]["title"], "is required");
    }

    #[test]
    fn accepts_data_directly() {
        let response: Response =
            fail!(StatusCode::UNPROCESSABLE_ENTITY, data = "quota exceeded");

        // Data supplied directly must not be wrapped in an object
        assert_eq!(response.data(), Some(&json!("quota exceeded")));
    }

    #[test]
    fn no_entries_serialises_empty_object() {
        let response: Response =
            fail!(StatusCode::BAD_REQUEST, Vec::<(&str, &str)>::new());

        // An empty pair list must still produce a data object
        assert_eq!(to_json(response)["data"], json!({}));
    }

    #[test]
    fn from_response_restores_fields() {
        let sent: Response =
            fail!(StatusCode::UNPROCESSABLE_ENTITY, sample_data());
        let http_response = sent
            .into_http_response()
            .expect("serialisation should succeed");
        let received: Response = Response::try_from(http_response)
            .expect("deserialisation should succeed");

        // Must restore the variant, data, and HTTP status
        assert_eq!(received.jsend_status(), Status::Fail);
        assert_eq!(received.data(), Some(&json!(sample_data())));
        assert_eq!(
            received.http_status(),
            Some(StatusCode::UNPROCESSABLE_ENTITY)
        );
    }
}
