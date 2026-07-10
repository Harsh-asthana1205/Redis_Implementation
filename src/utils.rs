use axum::{body::Body, response::Response};
use hyper::StatusCode;
use serde::Serialize;
use serde_json::json;

/// Success Response: Used for both Cache Hits and Database Results
pub fn generate_success_response<T: Serialize>(message: &str, data: Option<T>) -> Response<Body> {
    let response = json!({
        "status": "success",
        "message": message,
        "data": data.into_iter().next() // flattens Option for cleaner JSON output
    });

    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .body(Body::from(response.to_string()))
        .unwrap()
}

/// Error Response: Used for Database or Redis connection failures
pub fn generate_error_response(message: &str) -> Response<Body> {
    let response = json!({
        "status": "error",
        "message": message
    });

    Response::builder()
        .status(StatusCode::INTERNAL_SERVER_ERROR)
        .header("Content-Type", "application/json")
        .body(Body::from(response.to_string()))
        .unwrap()
}