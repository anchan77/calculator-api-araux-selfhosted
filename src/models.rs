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
/// Used for business logic errors like divide-by-zero (HTTP 400).
#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub detail: String,
}

/// A single validation error item matching FastAPI/Pydantic's format.
#[derive(Debug, Serialize)]
pub struct ValidationErrorItem {
    pub r#type: String,
    pub loc: Vec<serde_json::Value>,
    pub msg: String,
    pub input: serde_json::Value,
}

/// Validation error response matching FastAPI's `{"detail": [...]}` format.
/// Used for request validation errors (HTTP 422).
#[derive(Debug, Serialize)]
pub struct ValidationErrorResponse {
    pub detail: Vec<ValidationErrorItem>,
}

/// Validate a JSON value as a CalculationRequest, returning Pydantic-compatible errors.
pub fn validate_calculation_request(
    body: &serde_json::Value,
) -> Result<(f64, f64), ValidationErrorResponse> {
    let obj = body.as_object();
    let mut errors = Vec::new();
    let mut a_val = None;
    let mut b_val = None;

    if let Some(obj) = obj {
        // Validate field 'a'
        match obj.get("a") {
            None => {
                errors.push(ValidationErrorItem {
                    r#type: "missing".to_string(),
                    loc: vec![
                        serde_json::Value::String("body".into()),
                        serde_json::Value::String("a".into()),
                    ],
                    msg: "Field required".to_string(),
                    input: body.clone(),
                });
            }
            Some(v) => match v.as_f64() {
                Some(f) => a_val = Some(f),
                None => {
                    errors.push(ValidationErrorItem {
                        r#type: "float_parsing".to_string(),
                        loc: vec![
                            serde_json::Value::String("body".into()),
                            serde_json::Value::String("a".into()),
                        ],
                        msg: "Input should be a valid number, unable to parse string as a number"
                            .to_string(),
                        input: v.clone(),
                    });
                }
            },
        }

        // Validate field 'b'
        match obj.get("b") {
            None => {
                errors.push(ValidationErrorItem {
                    r#type: "missing".to_string(),
                    loc: vec![
                        serde_json::Value::String("body".into()),
                        serde_json::Value::String("b".into()),
                    ],
                    msg: "Field required".to_string(),
                    input: body.clone(),
                });
            }
            Some(v) => match v.as_f64() {
                Some(f) => b_val = Some(f),
                None => {
                    errors.push(ValidationErrorItem {
                        r#type: "float_parsing".to_string(),
                        loc: vec![
                            serde_json::Value::String("body".into()),
                            serde_json::Value::String("b".into()),
                        ],
                        msg: "Input should be a valid number, unable to parse string as a number"
                            .to_string(),
                        input: v.clone(),
                    });
                }
            },
        }
    } else {
        // Body is not a JSON object
        errors.push(ValidationErrorItem {
            r#type: "missing".to_string(),
            loc: vec![
                serde_json::Value::String("body".into()),
                serde_json::Value::String("a".into()),
            ],
            msg: "Field required".to_string(),
            input: body.clone(),
        });
        errors.push(ValidationErrorItem {
            r#type: "missing".to_string(),
            loc: vec![
                serde_json::Value::String("body".into()),
                serde_json::Value::String("b".into()),
            ],
            msg: "Field required".to_string(),
            input: body.clone(),
        });
    }

    if errors.is_empty() {
        Ok((a_val.unwrap(), b_val.unwrap()))
    } else {
        Err(ValidationErrorResponse { detail: errors })
    }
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
