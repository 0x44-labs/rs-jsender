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
