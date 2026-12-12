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
    use serde::{Deserialize, Serialize};
    use serde_json::{Value, from_slice};

    use crate::{IntoResponse, Response, Status};

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Song {
        title: String,
        album: String,
        writers: Vec<String>,
        duration: u32,
    }

    fn sample_data() -> Song {
        Song {
            title: "Touch".into(),
            album: "Random Access Memories".into(),
            writers: ["Daft Punk".into(), "Julian Casablancas".into()].to_vec(),
            duration: 499,
        }
    }

    fn to_json<R: IntoResponse + Serialize>(response: R) -> Value {
        let http_response = response
            .into_response()
            .expect("serialisation should succeed");
        from_slice(http_response.body()).expect("body should be valid JSON")
    }

    #[test]
    fn includes_status_and_data() {
        let response = success!(StatusCode::OK, sample_data());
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
        let response = success!(StatusCode::OK, sample_data());

        // JSend status must match the Success variant
        assert_eq!(response.jsend_status(), Status::Success);
    }

    #[test]
    fn http_status_carries_through() {
        let response = success!(StatusCode::OK, sample_data());

        // HTTP status must carry into http::Response
        let http_response = response
            .into_response()
            .expect("serialisation should succeed");
        assert_eq!(http_response.status(), StatusCode::OK);
    }

    #[test]
    fn from_response_restores_fields() {
        let sent = success!(StatusCode::CREATED, sample_data());
        let http_response =
            sent.into_response().expect("serialisation should succeed");
        let received = Response::<Song>::from_response(http_response)
            .expect("deserialisation should succeed");

        // Must restore the variant, data, and HTTP status
        assert_eq!(received.jsend_status(), Status::Success);
        assert_eq!(received.data(), Some(&sample_data()));
        assert_eq!(received.http_status(), StatusCode::CREATED);
    }

    #[test]
    fn from_response_rejects_missing_data() {
        let body = br#"{"status":"success"}"#.to_vec();
        let result: Result<Response, _> =
            Response::from_response(http::Response::new(body));

        // Success response must have a data key
        assert!(result.is_err());
    }

    #[test]
    fn accessor_returns_its_own_field() {
        let response = success!(StatusCode::OK, sample_data());

        // Must return the data the response was constructed with
        assert_eq!(response.data(), Some(&sample_data()));
    }

    #[test]
    fn accessors_return_none_when_absent() {
        let response: Response = success!(StatusCode::NO_CONTENT);

        // Variant must hold None when constructed without data
        assert_eq!(response.data(), None);

        // Success responses never have a message or code
        assert_eq!(response.message(), None);
        assert_eq!(response.code(), None);
    }
}
