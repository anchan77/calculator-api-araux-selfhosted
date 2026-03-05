//! Request and response data models, plus error-to-HTTP mapping.

use actix_web::{HttpResponse, ResponseError};
use serde::{Deserialize, Serialize};

use crate::core::CoreError;

/// Request body for arithmetic calculation endpoints (`POST /add`, etc.).
///
/// Equivalent to the Python `CalculationRequest` Pydantic model.
#[derive(Debug, Deserialize)]
pub struct CalculationRequest {
    pub a: f64,
    pub b: f64,
}

/// Response body for arithmetic calculation endpoints.
///
/// Equivalent to the Python `ResultResponse` Pydantic model.
#[derive(Debug, Serialize)]
pub struct ResultResponse {
    pub result: f64,
}

/// Error response body matching FastAPI's `{"detail": "<message>"}` format.
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub detail: String,
}

/// Implement `ResponseError` for `CoreError` so that returning
/// `Err(CoreError::DivisionByZero)` from a handler auto-converts
/// to an HTTP 400 JSON response with `{"detail": "Cannot divide by zero"}`.
impl ResponseError for CoreError {
    fn status_code(&self) -> actix_web::http::StatusCode {
        match self {
            CoreError::DivisionByZero => actix_web::http::StatusCode::BAD_REQUEST,
        }
    }

    fn error_response(&self) -> HttpResponse {
        let body = ErrorResponse {
            detail: self.to_string(),
        };
        HttpResponse::build(self.status_code()).json(body)
    }
}
