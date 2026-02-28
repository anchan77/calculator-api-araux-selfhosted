//! HTTP route handlers and route configuration.

use actix_web::{web, HttpResponse};

use crate::core;
use crate::models::{AppError, OperationRequest, ResultResponse};

/// POST /add — add two numbers.
async fn add_handler(
    body: web::Json<OperationRequest>,
) -> Result<HttpResponse, AppError> {
    let result = core::add(body.a, body.b);
    Ok(HttpResponse::Ok().json(ResultResponse { result }))
}

/// POST /subtract — subtract b from a.
async fn subtract_handler(
    body: web::Json<OperationRequest>,
) -> Result<HttpResponse, AppError> {
    let result = core::subtract(body.a, body.b);
    Ok(HttpResponse::Ok().json(ResultResponse { result }))
}

/// POST /multiply — multiply two numbers.
async fn multiply_handler(
    body: web::Json<OperationRequest>,
) -> Result<HttpResponse, AppError> {
    let result = core::multiply(body.a, body.b);
    Ok(HttpResponse::Ok().json(ResultResponse { result }))
}

/// POST /divide — divide a by b, returning 400 on divide-by-zero.
async fn divide_handler(
    body: web::Json<OperationRequest>,
) -> Result<HttpResponse, AppError> {
    let result = core::divide(body.a, body.b)?;
    Ok(HttpResponse::Ok().json(ResultResponse { result }))
}

/// Register all arithmetic routes on the given service config.
pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.route("/add", web::post().to(add_handler))
        .route("/subtract", web::post().to(subtract_handler))
        .route("/multiply", web::post().to(multiply_handler))
        .route("/divide", web::post().to(divide_handler));
}
