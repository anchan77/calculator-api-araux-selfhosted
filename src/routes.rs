/// HTTP route handlers for the calculator API.

use actix_web::{web, HttpResponse};

use crate::core;
use crate::models::{ApiError, CalculationRequest, ResultResponse};

/// GET /health — Simple health check endpoint.
async fn health() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({"status": "ok"}))
}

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
/// Returns HTTP 400 with {"detail": "Cannot divide by zero"} if b is zero.
async fn api_divide(
    req: web::Json<CalculationRequest>,
) -> Result<HttpResponse, ApiError> {
    let result = core::divide(req.a, req.b)?;
    Ok(HttpResponse::Ok().json(ResultResponse { result }))
}

/// Configure all arithmetic routes.
pub fn configure(cfg: &mut web::ServiceConfig) {
    // Return 422 (not 400) for JSON deserialization errors, matching FastAPI's
    // validation error format: {"detail": [{"loc": [...], "msg": "...", "type": "..."}]}
    let json_cfg = web::JsonConfig::default().error_handler(|err, _req| {
        let msg = err.to_string();
        let response = HttpResponse::UnprocessableEntity()
            .json(serde_json::json!({
                "detail": [
                    {
                        "loc": ["body"],
                        "msg": msg,
                        "type": "value_error"
                    }
                ]
            }));
        actix_web::error::InternalError::from_response(err, response).into()
    });

    cfg.app_data(json_cfg)
        .service(
            web::resource("/health").route(web::get().to(health)),
        )
        .service(
            web::resource("/add").route(web::post().to(api_add)),
        )
        .service(
            web::resource("/subtract").route(web::post().to(api_subtract)),
        )
        .service(
            web::resource("/multiply").route(web::post().to(api_multiply)),
        )
        .service(
            web::resource("/divide").route(web::post().to(api_divide)),
        );
}
