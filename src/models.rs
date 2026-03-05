/// Request and response models for the calculator API.

use serde::{Deserialize, Serialize};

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
