use axum::{body::Body, http::request::Builder, response::Response, Json};
use hyper::StatusCode;
use serde::{Serialize, Serializer};
use serde_json::{json, Value};

// function to generate error response
pub(crate) fn create_error_response(message: &str) -> Result<Response<Body>, String> {
    let response_json = json!({
        "apiresponse": "errors",
        "errors": [
            {
                "message": message,
                "type": "DatabaseError",
                "code": 500,
                "trace_id": ""
            }
        ]
    });
    Response::builder()
        .status(StatusCode::INTERNAL_SERVER_ERROR)
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_string(&response_json).unwrap()))
        .map_err(|err| err.to_string())
}

pub fn create_success_response(message: &str, module_type: &str) -> Result<Response<Body>, String> {
    let response_json = json!({
        "apiresponse": "success",
        "success": [
            {
                "message": message,
                "type": module_type,
                "code": 200,
                "trace_id": ""
            }
        ],
        "data": ""
    });
    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_string(&response_json).unwrap()))
        .map_err(|err| err.to_string())
}

pub fn create_error_json_response(message: &str) -> Result<Json<Value>, String> {
    let response_json = json!({
        "apiresponse": "errors",
        "errors": [
            {
                "message": message,
                "type": "DatabaseError",
                "code": 500,
                "trace_id": ""
            }
        ]
    });

    Ok(Json(response_json))
}

pub fn create_success_json_response(
    message: &str,
    module_type: &str,
) -> Result<Json<Value>, String> {
    let response_json = json!({
        "apiresponse": "success",
        "success": [
            {
                "message": message,
                "type": module_type,
                "code": 200,
                "trace_id": ""
            }
        ],
        "data": ""
    });

    Ok(Json(response_json))
}

pub fn create_success_json_response_v2<T>(
    message: &str,
    module_type: &str,
    data: Option<T>,
) -> Result<Json<Value>, String>
where
    T: Serialize + std::default::Default,
{
    let response_json = json!({
        "apiresponse": "success",
        "success": [
            {
                "message": message,
                "type": module_type,
                "code": 200,
                "trace_id": ""
            }
        ],
        "data": data.unwrap_or_default()
    });

    Ok(Json(response_json))
}

pub fn create_success_response_v2<T>(
    message: &str,
    module_type: &str,
    data: Option<T>,
) -> Result<Response<Body>, String>
where
    T: Serialize + std::default::Default,
{
    let response_json = json!({
        "apiresponse": "success",
        "success": [
            {
                "message": message,
                "type": module_type,
                "code": 200,
                "trace_id": ""
            }
        ],
        "data": data.unwrap_or_default()
    });

    Response::builder()
        .status(StatusCode::OK)
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_string(&response_json).unwrap()))
        .map_err(|err| err.to_string())
}

pub fn generate_token_error_response(token_status: &str) -> Response<Body> {
    let response = json!({
        "apiresponse": "error",
        "error": [
            {
                "message": "Access forbidden without a valid JWT token.",
                "token_status": token_status,
                "type": "InvalidToken",
                "code": 403,
                "trace_id": ""
            }
        ],
    });

    Response::builder()
        .status(403)
        .header("content-type", "application/json")
        .body(Body::from(response.to_string()))
        .unwrap()
}

pub fn generate_error_response(message: &str) -> Response<Body> {
    let response = json!({
        "apiresponse": "error",
        "error": [
            {
                "message": message,
                "type": "InvalidValue",
                "code": 400,
                "trace_id": ""
            }
        ],
    });

    Response::builder()
        .status(400)
        .header("content-type", "application/json")
        .body(Body::from(response.to_string()))
        .unwrap()
}

pub fn generate_success_response<T: Serialize>(message: &str, data: Option<T>) -> Response<Body> {
    // Serialize the data using serde_json::json! macro which requires T to implement Serialize
    let response = json!({
        "apiresponse": "success",
        "success": [
            {
                "message": message,
                "data": data,
                "type": "Success",
                "code": 200,
                "trace_id": ""
            }
        ],
    });

    // Build the HTTP response
    Response::builder()
        .status(200)
        .header("content-type", "application/json")
        .body(Body::from(response.to_string()))
        .unwrap()
}

pub fn generate_internal_server_error_response(message: &str) -> Response<Body> {
    let response = json!({
        "apiresponse": "error",
        "error": [
            {
                "message": message,
                "type": "InternalServerError",
                "code": 500,
                "trace_id": ""
            }
        ],
    });

    Response::builder()
        .status(500)
        .header("content-type", "application/json")
        .body(Body::from(response.to_string()))
        .unwrap()
}


pub fn error_response(message: &str) -> Response<Body> {
    let response = json!({
        "apiresponse": "error",
        "error": [
            {
                "message": message,
                "type": "InvalidValue",
                "code": 400,
                "trace_id": ""
            }
        ],
    });

    Response::builder()
        .status(400)
        .header("content-type", "application/json")
        .body(Body::from(response.to_string()))
        .unwrap()
}


use chrono::{NaiveDate, Datelike};

pub fn serialize_naive_date<S>(date: &Option<NaiveDate>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    match date {
        Some(d) => {
            let formatted_date = format!("{:02}/{:02}/{:02}", d.day(), d.month(), d.year() % 100);
            serializer.serialize_str(&formatted_date)
        }
        None => serializer.serialize_none(),
    }
}

pub fn extract_filter_criteria(headers: &hyper::HeaderMap) -> Result<Value, Response<Body>> {
    let filter_criteria = match headers.get("Filtercriteria") {
        Some(value) => value.to_str().map_err(|_| {
            Response::builder()
                .status(StatusCode::BAD_REQUEST)
                .body(Body::from("Invalid Filtercriteria header"))
                .unwrap()
        })?,
        None => return Err(Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body(Body::from("Filtercriteria header is missing"))
            .unwrap()),
    };

    let filter: Value = serde_json::from_str(filter_criteria).map_err(|_| {
        Response::builder()
            .status(StatusCode::BAD_REQUEST)
            .body(Body::from("Invalid JSON in Filtercriteria header"))
            .unwrap()
    })?;

    Ok(filter)
}

pub fn generate_generic_response<T: Serialize>(
    status: &str,
    message: &str,
    data: Option<T>,
    error: Option<&str>,
    http_status_code: StatusCode
) -> Response<Body> {
    let response = json!({
        "status": status,
        "message": message,
        "data": data,
        "error": error,
    });

    Response::builder()
        .status(http_status_code)
        .header("content-type", "application/json")
        .body(Body::from(response.to_string()))
        .unwrap()
}


pub fn bad_request_response(message: &str, error: Option<&str>) -> Response<Body> {
    generate_generic_response("bad request", message, Some(json!({})), error, StatusCode::BAD_REQUEST)
}

pub fn not_found_response(message: &str, error: Option<&str>) -> Response<Body> {
    generate_generic_response("not found error", message, Some(json!({})), error, StatusCode::NOT_FOUND)
}

pub fn internal_server_error_response(message: &str, error: Option<&str>) -> Response<Body> {
    generate_generic_response("internal server error", message, Some(json!({})), error, StatusCode::INTERNAL_SERVER_ERROR)
}

pub fn success_response<T: Serialize>(message: &str, data: Option<T>) -> Response<Body> {
    generate_generic_response("success", message, data, Some("False"), StatusCode::OK)
}