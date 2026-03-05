//! HTTP route handlers for arithmetic endpoints.

use actix_web::{web, HttpResponse};

use crate::core;
use crate::models::{CalculationRequest, ResultResponse, ValidationErrorItem, ValidationErrorResponse};

/// POST /add — Add two numbers.
async fn api_add(req: web::Json<CalculationRequest>) -> HttpResponse {
    let result = core::add(req.a, req.b);
    HttpResponse::Ok().json(ResultResponse { result })
}

/// POST /subtract — Subtract b from a.
async fn api_subtract(req: web::Json<CalculationRequest>) -> HttpResponse {
    let result = core::subtract(req.a, req.b);
    HttpResponse::Ok().json(ResultResponse { result })
}

/// POST /multiply — Multiply two numbers.
async fn api_multiply(req: web::Json<CalculationRequest>) -> HttpResponse {
    let result = core::multiply(req.a, req.b);
    HttpResponse::Ok().json(ResultResponse { result })
}

/// POST /divide — Divide a by b.
///
/// Returns HTTP 400 with `{"detail": "Cannot divide by zero"}` if b is zero,
/// thanks to the `ResponseError` implementation on `CoreError`.
async fn api_divide(
    req: web::Json<CalculationRequest>,
) -> Result<HttpResponse, crate::core::CoreError> {
    let result = core::divide(req.a, req.b)?;
    Ok(HttpResponse::Ok().json(ResultResponse { result }))
}

/// GET /health — Simple health check endpoint.
async fn health() -> HttpResponse {
    HttpResponse::Ok().finish()
}

/// Register all arithmetic routes on the given service config.
pub fn configure(cfg: &mut web::ServiceConfig) {
    let json_cfg = web::JsonConfig::default().error_handler(|err, _req| {
        let msg = err.to_string();
        let body = ValidationErrorResponse {
            detail: vec![ValidationErrorItem {
                msg: msg.clone(),
                r#type: "value_error".to_string(),
                loc: vec![serde_json::Value::String("body".to_string())],
            }],
        };
        let response = HttpResponse::UnprocessableEntity().json(body);
        actix_web::error::InternalError::from_response(err, response).into()
    });

    cfg.service(
        web::scope("")
            .app_data(json_cfg)
            .route("/health", web::get().to(health))
            .route("/add", web::post().to(api_add))
            .route("/subtract", web::post().to(api_subtract))
            .route("/multiply", web::post().to(api_multiply))
            .route("/divide", web::post().to(api_divide)),
    );
}
