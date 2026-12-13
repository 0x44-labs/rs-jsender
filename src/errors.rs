/// JSend to [http] response serialisation errors.
#[derive(Debug)]
pub enum ResponseError {
    /// Failed to JSON serialise response body.
    Serialise(serde_json::Error),

    /// Response HTTP status unknown.
    Status,
}

impl std::fmt::Display for ResponseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let msg = match self {
            Self::Serialise(e) => return core::fmt::Display::fmt(e, f),
            Self::Status => "response HTTP status unknown",
        };
        f.write_str(msg)
    }
}

impl std::error::Error for ResponseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Serialise(e) => Some(e),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for ResponseError {
    fn from(value: serde_json::Error) -> Self {
        Self::Serialise(value)
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    /// Expected [Display](core::fmt::Display) output.
    fn expected_display(err: &ResponseError) -> &'static str {
        match err {
            ResponseError::Serialise(e) => e.to_string().leak(),
            ResponseError::Status => "response HTTP status unknown",
        }
    }

    fn serialise() -> ResponseError {
        serde_json::from_str::<serde_json::Value>("{")
            .unwrap_err()
            .into()
    }

    fn all_variants() -> Vec<(ResponseError, &'static str)> {
        vec![
            (serialise(), "Serialise"),
            (ResponseError::Status, "Status"),
        ]
    }

    #[test]
    fn display_matches_for_every_variant() {
        for (err, _) in all_variants() {
            assert_eq!(err.to_string(), expected_display(&err));
        }
    }

    #[test]
    fn debug_output_is_the_variant_name() {
        for (err, name) in all_variants() {
            let debug = format!("{err:?}");

            // Wrapped variants carry the wrapped error's debug output.
            if err.source().is_some() {
                assert!(debug.starts_with(&format!("{name}(")));
            } else {
                assert_eq!(debug, name);
            }
        }
    }

    #[test]
    fn conforms_to_std_error() {
        fn assert_bounds<T: Send + Sync + 'static>() {}
        assert_bounds::<ResponseError>();

        for (err, name) in all_variants() {
            let expected = expected_display(&err);
            let wrapped = matches!(name, "Serialise");
            let dyn_err: &dyn std::error::Error = &err;

            // Wrapped variants expose the wrapped error as their source.
            match dyn_err.source() {
                Some(source) => {
                    assert!(wrapped);
                    assert_eq!(source.to_string(), expected);
                }
                None => assert!(!wrapped),
            }
            assert_eq!(dyn_err.to_string(), expected);
        }

        // Converts into a boxed error via `?`
        fn fallible() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
            Err(ResponseError::Status)?
        }
        let boxed = fallible().unwrap_err();
        assert_eq!(boxed.to_string(), "response HTTP status unknown");
    }
}
