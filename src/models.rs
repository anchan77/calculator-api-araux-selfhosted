//! Request/response models and application error types.

use actix_web::{HttpResponse, ResponseError};
use serde::{Deserialize, Serialize};
use std::fmt;
use utoipa::ToSchema;

// ---------------------------------------------------------------------------
// Request models
// ---------------------------------------------------------------------------

/// Request body for arithmetic operation endpoints (`/add`, `/subtract`, etc.).
#[derive(Debug, Deserialize, ToSchema)]
pub struct OperationRequest {
    /// First operand.
    pub a: f64,
    /// Second operand.
    pub b: f64,
}

// ---------------------------------------------------------------------------
// Response models
// ---------------------------------------------------------------------------

/// Response body containing the result of an arithmetic operation.
#[derive(Debug, Serialize, ToSchema)]
pub struct ResultResponse {
    /// The computed result.
    pub result: f64,
}

/// Generic error response body matching the FastAPI convention.
#[derive(Debug, Serialize, Deserialize, ToSchema)]
pub struct ErrorResponse {
    /// Human-readable error message.
    pub detail: String,
}

// ---------------------------------------------------------------------------
// Application-level errors
// ---------------------------------------------------------------------------

/// Unified error type for HTTP handlers.
///
/// Implements `actix_web::ResponseError` so it can be used as the `Err`
/// variant in handler return types, producing consistent JSON error bodies
/// of the form `{"detail": "..."}`.
#[derive(Debug)]
pub enum AppError {
    /// 400 Bad Request (e.g., divide-by-zero).
    BadRequest(String),
    /// 404 Not Found (e.g., missing calculation record).
    NotFound(String),
    /// 422 Unprocessable Entity (validation errors, FastAPI-compatible).
    ValidationError(serde_json::Value),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::BadRequest(msg) => write!(f, "{msg}"),
            AppError::NotFound(msg) => write!(f, "{msg}"),
            AppError::ValidationError(detail) => write!(f, "{detail}"),
        }
    }
}

impl ResponseError for AppError {
    fn error_response(&self) -> HttpResponse {
        match self {
            AppError::BadRequest(msg) => {
                HttpResponse::BadRequest().json(ErrorResponse { detail: msg.clone() })
            }
            AppError::NotFound(msg) => {
                HttpResponse::NotFound().json(ErrorResponse { detail: msg.clone() })
            }
            AppError::ValidationError(detail) => {
                HttpResponse::build(actix_web::http::StatusCode::UNPROCESSABLE_ENTITY)
                    .json(serde_json::json!({ "detail": detail }))
            }
        }
    }
}

/// Allow converting a `DivideByZeroError` from `core.rs` into an `AppError`.
impl From<crate::core::DivideByZeroError> for AppError {
    fn from(err: crate::core::DivideByZeroError) -> Self {
        AppError::BadRequest(err.to_string())
    }
}
