# JSender: JSend in Pure Rust

![Crates.io Version](https://img.shields.io/crates/v/jsender)
![Crates.io License](https://img.shields.io/crates/l/jsender)
![docs.rs](https://img.shields.io/docsrs/jsender)

Pure Rust implementation of the [JSend specification](https://github.com/omniti-labs/jsend) for JSON response bodies.

[Documentation](https://docs.rs/jsender/)

## About

This crate provides three macros for constructing **JSend** response bodies as `Success`, `Fail`, and `Error` variants of a `Response` enum. Each response is paired with the [http::StatusCode](https://docs.rs/http/latest/http/status/struct.StatusCode.html) it should be served with, passed as the first argument to any given macro. The `success!` macro additionally takes optional data, `fail!` takes either key/value pairs or `data = ...`, and `error!` takes a message with optional `code` and `data` arguments.

The `Response<T>` enum is generic over the type of `data` in all three variants, defaulting to `serde_json::Value`. Key/value pairs passed to `fail!` always build a `Value`.

The `IntoResponse` trait, implemented by `Response`, applies the paired status code when it serialises the response into an [http::Response](https://docs.rs/http/latest/http/response/struct.Response.html). For deserialisation, the `Response::from_response` function parses an `http::Response` back into a `Response`, retaining its status code. Building on the `http` crate keeps the crate decoupled from any particular web framework, so it can sit in front of any server stack that uses the `http::Response` type.

## Minimum Supported Rust Version

Rust **1.85.1** or higher.

## License

Licensed under the [MIT License](https://opensource.org/license/MIT).