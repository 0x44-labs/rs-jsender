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
