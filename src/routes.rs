//! HTTP route handlers for arithmetic endpoints.

use actix_web::{web, HttpResponse};

use crate::core;
use crate::models::{validate_calculation_request, ErrorResponse, ResultResponse};

/// POST /add — Add two numbers.
async fn api_add(body: web::Json<serde_json::Value>) -> HttpResponse {
    match validate_calculation_request(&body) {
        Ok((a, b)) => {
            let result = core::add(a, b);
            HttpResponse::Ok().json(ResultResponse { result })
        }
        Err(validation_err) => HttpResponse::UnprocessableEntity().json(validation_err),
    }
}

/// POST /subtract — Subtract b from a.
async fn api_subtract(body: web::Json<serde_json::Value>) -> HttpResponse {
    match validate_calculation_request(&body) {
        Ok((a, b)) => {
            let result = core::subtract(a, b);
            HttpResponse::Ok().json(ResultResponse { result })
        }
        Err(validation_err) => HttpResponse::UnprocessableEntity().json(validation_err),
    }
}

/// POST /multiply — Multiply two numbers.
async fn api_multiply(body: web::Json<serde_json::Value>) -> HttpResponse {
    match validate_calculation_request(&body) {
        Ok((a, b)) => {
            let result = core::multiply(a, b);
            HttpResponse::Ok().json(ResultResponse { result })
        }
        Err(validation_err) => HttpResponse::UnprocessableEntity().json(validation_err),
    }
}

/// POST /divide — Divide a by b.
///
/// Returns HTTP 400 with `{"detail": "Cannot divide by zero"}` if b is zero.
async fn api_divide(body: web::Json<serde_json::Value>) -> HttpResponse {
    match validate_calculation_request(&body) {
        Ok((a, b)) => match core::divide(a, b) {
            Ok(result) => HttpResponse::Ok().json(ResultResponse { result }),
            Err(e) => HttpResponse::BadRequest().json(ErrorResponse {
                detail: e.to_string(),
            }),
        },
        Err(validation_err) => HttpResponse::UnprocessableEntity().json(validation_err),
    }
}

/// GET /health — Simple health check endpoint.
async fn health() -> HttpResponse {
    HttpResponse::Ok().finish()
}

/// Register all arithmetic routes on the given service config.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("")
            .route("/health", web::get().to(health))
            .route("/add", web::post().to(api_add))
            .route("/subtract", web::post().to(api_subtract))
            .route("/multiply", web::post().to(api_multiply))
            .route("/divide", web::post().to(api_divide)),
    );
}
