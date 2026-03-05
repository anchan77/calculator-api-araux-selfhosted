/// HTTP route handlers for the calculator API.

use actix_web::{web, HttpResponse};
use serde_json::Value;

use crate::core;
use crate::models::{ApiError, ResultResponse};

/// Validate and extract `a` and `b` from raw JSON body, producing
/// Pydantic v2-compatible validation errors (422) when fields are
/// missing or have wrong types.
fn validate_calc_request(body: &Value) -> Result<(f64, f64), HttpResponse> {
    let obj = match body.as_object() {
        Some(o) => o,
        None => {
            return Err(HttpResponse::UnprocessableEntity().json(serde_json::json!({
                "detail": [{
                    "type": "missing",
                    "loc": ["body", "a"],
                    "msg": "Field required",
                    "input": body
                }, {
                    "type": "missing",
                    "loc": ["body", "b"],
                    "msg": "Field required",
                    "input": body
                }]
            })));
        }
    };

    let mut errors: Vec<Value> = Vec::new();

    // Validate field "a"
    let a_val = match obj.get("a") {
        None => {
            errors.push(serde_json::json!({
                "type": "missing",
                "loc": ["body", "a"],
                "msg": "Field required",
                "input": body
            }));
            None
        }
        Some(v) => match v.as_f64() {
            Some(n) => Some(n),
            None => {
                errors.push(serde_json::json!({
                    "type": "float_parsing",
                    "loc": ["body", "a"],
                    "msg": "Input should be a valid number, unable to parse string as a number",
                    "input": v
                }));
                None
            }
        },
    };

    // Validate field "b"
    let b_val = match obj.get("b") {
        None => {
            errors.push(serde_json::json!({
                "type": "missing",
                "loc": ["body", "b"],
                "msg": "Field required",
                "input": body
            }));
            None
        }
        Some(v) => match v.as_f64() {
            Some(n) => Some(n),
            None => {
                errors.push(serde_json::json!({
                    "type": "float_parsing",
                    "loc": ["body", "b"],
                    "msg": "Input should be a valid number, unable to parse string as a number",
                    "input": v
                }));
                None
            }
        },
    };

    if !errors.is_empty() {
        return Err(HttpResponse::UnprocessableEntity().json(serde_json::json!({
            "detail": errors
        })));
    }

    Ok((a_val.unwrap(), b_val.unwrap()))
}

/// GET /health — Simple health check endpoint.
async fn health() -> HttpResponse {
    HttpResponse::Ok().json(serde_json::json!({"status": "ok"}))
}

/// POST /add — Add two numbers.
async fn api_add(body: web::Json<Value>) -> HttpResponse {
    let (a, b) = match validate_calc_request(&body) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let result = core::add(a, b);
    HttpResponse::Ok().json(ResultResponse { result })
}

/// POST /subtract — Subtract b from a.
async fn api_subtract(body: web::Json<Value>) -> HttpResponse {
    let (a, b) = match validate_calc_request(&body) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let result = core::subtract(a, b);
    HttpResponse::Ok().json(ResultResponse { result })
}

/// POST /multiply — Multiply two numbers.
async fn api_multiply(body: web::Json<Value>) -> HttpResponse {
    let (a, b) = match validate_calc_request(&body) {
        Ok(pair) => pair,
        Err(resp) => return resp,
    };
    let result = core::multiply(a, b);
    HttpResponse::Ok().json(ResultResponse { result })
}

/// POST /divide — Divide a by b.
/// Returns HTTP 400 with {"detail": "Cannot divide by zero"} if b is zero.
async fn api_divide(body: web::Json<Value>) -> Result<HttpResponse, ApiError> {
    let (a, b) = match validate_calc_request(&body) {
        Ok(pair) => pair,
        Err(resp) => return Ok(resp),
    };
    let result = core::divide(a, b)?;
    Ok(HttpResponse::Ok().json(ResultResponse { result }))
}

/// Configure all arithmetic routes.
pub fn configure(cfg: &mut web::ServiceConfig) {
    // Fallback: if body isn't valid JSON at all, return 422 matching FastAPI.
    let json_cfg = web::JsonConfig::default().error_handler(|err, _req| {
        let msg = err.to_string();
        let response = HttpResponse::UnprocessableEntity().json(serde_json::json!({
            "detail": [{
                "type": "json_invalid",
                "loc": ["body"],
                "msg": msg,
                "input": null
            }]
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
