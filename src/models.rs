/// Request and response models for the calculator API.

use actix_web::{HttpResponse, ResponseError};
use serde::{Deserialize, Serialize};
use std::fmt;

use crate::core::CoreError;

/// Request body for arithmetic calculation endpoints.
/// Equivalent to Python's CalculationRequest(BaseModel).
#[derive(Debug, Deserialize)]
pub struct CalculationRequest {
    pub a: f64,
    pub b: f64,
}

/// Response body for arithmetic calculation endpoints.
/// Equivalent to Python's ResultResponse(BaseModel).
#[derive(Debug, Serialize)]
pub struct ResultResponse {
    pub result: f64,
}

/// Error response body matching FastAPI's {"detail": "..."} format.
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub detail: String,
}

/// API-level error type that maps domain errors to HTTP responses.
/// Implements actix_web::ResponseError to auto-convert errors to
/// proper HTTP status codes with {"detail": "..."} JSON body.
#[derive(Debug)]
pub enum ApiError {
    /// Wraps a core arithmetic error (e.g., division by zero → HTTP 400).
    Core(CoreError),
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApiError::Core(e) => write!(f, "{e}"),
        }
    }
}

impl From<CoreError> for ApiError {
    fn from(err: CoreError) -> Self {
        ApiError::Core(err)
    }
}

impl ResponseError for ApiError {
    fn status_code(&self) -> actix_web::http::StatusCode {
        match self {
            ApiError::Core(CoreError::DivisionByZero) => actix_web::http::StatusCode::BAD_REQUEST,
        }
    }

    fn error_response(&self) -> HttpResponse {
        let body = ErrorResponse {
            detail: self.to_string(),
        };
        HttpResponse::build(self.status_code()).json(body)
    }
}
