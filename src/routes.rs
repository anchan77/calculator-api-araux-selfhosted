//! HTTP route handlers and route configuration.

use actix_web::{web, HttpResponse};
use serde_json::json;

use crate::core;
use crate::models::{AppError, OperationRequest, ResultResponse};

struct FieldError {
    error_type: &'static str,
    msg: &'static str,
}

fn extract_f64(v: &serde_json::Value) -> Result<f64, FieldError> {
    match v {
        serde_json::Value::Number(n) => n.as_f64().ok_or(FieldError {
            error_type: "float_parsing",
            msg: "Input should be a valid number, unable to parse string as a number",
        }),
        _ => Err(FieldError {
            error_type: "float_parsing",
            msg: "Input should be a valid number, unable to parse string as a number",
        }),
    }
}

/// Validate and parse an OperationRequest from raw bytes, producing
/// FastAPI-compatible 422 validation errors on failure.
fn validate_operation_request(body: &[u8]) -> Result<OperationRequest, AppError> {
    let value: serde_json::Value = serde_json::from_slice(body).map_err(|_| {
        AppError::ValidationError(json!([{
            "type": "value_error",
            "loc": ["body"],
            "msg": "Invalid JSON",
            "input": null
        }]))
    })?;

    // Keep a clone of the whole input for "missing field" error messages.
    let input = value.clone();

    let map = match value {
        serde_json::Value::Object(m) => m,
        _ => {
            return Err(AppError::ValidationError(json!([{
                "type": "value_error",
                "loc": ["body"],
                "msg": "Expected an object",
                "input": input
            }])));
        }
    };

    let mut errors = Vec::new();

    // Validate field "a"
    let a_val = match map.get("a") {
        None => {
            errors.push(json!({
                "type": "missing",
                "loc": ["body", "a"],
                "msg": "Field required",
                "input": input.clone()
            }));
            None
        }
        Some(v) => match extract_f64(v) {
            Ok(n) => Some(n),
            Err(e) => {
                errors.push(json!({
                    "type": e.error_type,
                    "loc": ["body", "a"],
                    "msg": e.msg,
                    "input": v.clone()
                }));
                None
            }
        },
    };

    // Validate field "b"
    let b_val = match map.get("b") {
        None => {
            errors.push(json!({
                "type": "missing",
                "loc": ["body", "b"],
                "msg": "Field required",
                "input": input.clone()
            }));
            None
        }
        Some(v) => match extract_f64(v) {
            Ok(n) => Some(n),
            Err(e) => {
                errors.push(json!({
                    "type": e.error_type,
                    "loc": ["body", "b"],
                    "msg": e.msg,
                    "input": v.clone()
                }));
                None
            }
        },
    };

    if !errors.is_empty() {
        return Err(AppError::ValidationError(serde_json::Value::Array(errors)));
    }

    Ok(OperationRequest {
        a: a_val.unwrap(),
        b: b_val.unwrap(),
    })
}

/// GET /health — simple health check.
async fn health_handler() -> HttpResponse {
    HttpResponse::Ok().json(json!({"status": "ok"}))
}

/// POST /add — add two numbers.
async fn add_handler(body: web::Bytes) -> Result<HttpResponse, AppError> {
    let req = validate_operation_request(&body)?;
    let result = core::add(req.a, req.b);
    Ok(HttpResponse::Ok().json(ResultResponse { result }))
}

/// POST /subtract — subtract b from a.
async fn subtract_handler(body: web::Bytes) -> Result<HttpResponse, AppError> {
    let req = validate_operation_request(&body)?;
    let result = core::subtract(req.a, req.b);
    Ok(HttpResponse::Ok().json(ResultResponse { result }))
}

/// POST /multiply — multiply two numbers.
async fn multiply_handler(body: web::Bytes) -> Result<HttpResponse, AppError> {
    let req = validate_operation_request(&body)?;
    let result = core::multiply(req.a, req.b);
    Ok(HttpResponse::Ok().json(ResultResponse { result }))
}

/// POST /divide — divide a by b, returning 400 on divide-by-zero.
async fn divide_handler(body: web::Bytes) -> Result<HttpResponse, AppError> {
    let req = validate_operation_request(&body)?;
    let result = core::divide(req.a, req.b)?;
    Ok(HttpResponse::Ok().json(ResultResponse { result }))
}

/// Register all routes on the given service config.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/health", web::get().to(health_handler))
        .route("/add", web::get().to(health_handler))
        .route("/add", web::post().to(add_handler))
        .route("/subtract", web::post().to(subtract_handler))
        .route("/multiply", web::post().to(multiply_handler))
        .route("/divide", web::post().to(divide_handler));
}
