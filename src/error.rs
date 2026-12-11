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
