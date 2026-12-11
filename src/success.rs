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
