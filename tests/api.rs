//! Integration tests for the arithmetic API endpoints.

use actix_web::{test, web, App};
use calculator_api::db;
use calculator_api::models::ErrorResponse;
use calculator_api::routes;
use sqlx::SqlitePool;

/// Helper: create an in-memory SQLite pool with schema initialized.
async fn setup_pool() -> SqlitePool {
    let pool = db::create_pool("sqlite::memory:")
        .await
        .expect("Failed to create in-memory DB pool");
    db::init_schema(&pool)
        .await
        .expect("Failed to init schema");
    pool
}

// -------------------------------------------------------------------------
// POST /add
// -------------------------------------------------------------------------

#[actix_web::test]
async fn test_add_positive_numbers() {
    let pool = setup_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/add")
        .set_json(serde_json::json!({"a": 5.0, "b": 3.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 8.0);
}

#[actix_web::test]
async fn test_add_negative_numbers() {
    let pool = setup_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/add")
        .set_json(serde_json::json!({"a": -2.0, "b": -3.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], -5.0);
}

#[actix_web::test]
async fn test_add_with_zero() {
    let pool = setup_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/add")
        .set_json(serde_json::json!({"a": 7.0, "b": 0.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 7.0);
}

// -------------------------------------------------------------------------
// POST /subtract
// -------------------------------------------------------------------------

#[actix_web::test]
async fn test_subtract_positive_numbers() {
    let pool = setup_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/subtract")
        .set_json(serde_json::json!({"a": 10.0, "b": 4.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 6.0);
}

#[actix_web::test]
async fn test_subtract_negative_result() {
    let pool = setup_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/subtract")
        .set_json(serde_json::json!({"a": 3.0, "b": 7.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], -4.0);
}

// -------------------------------------------------------------------------
// POST /multiply
// -------------------------------------------------------------------------

#[actix_web::test]
async fn test_multiply_positive_numbers() {
    let pool = setup_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/multiply")
        .set_json(serde_json::json!({"a": 3.0, "b": 4.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 12.0);
}

#[actix_web::test]
async fn test_multiply_by_zero() {
    let pool = setup_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/multiply")
        .set_json(serde_json::json!({"a": 5.0, "b": 0.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 0.0);
}

// -------------------------------------------------------------------------
// POST /divide
// -------------------------------------------------------------------------

#[actix_web::test]
async fn test_divide_positive_numbers() {
    let pool = setup_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/divide")
        .set_json(serde_json::json!({"a": 10.0, "b": 4.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 2.5);
}

#[actix_web::test]
async fn test_divide_by_zero_returns_400() {
    let pool = setup_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/divide")
        .set_json(serde_json::json!({"a": 5.0, "b": 0.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 400);
    let body: ErrorResponse = test::read_body_json(resp).await;
    assert_eq!(body.detail, "Cannot divide by zero");
}

#[actix_web::test]
async fn test_divide_zero_numerator() {
    let pool = setup_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/divide")
        .set_json(serde_json::json!({"a": 0.0, "b": 5.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 0.0);
}

#[actix_web::test]
async fn test_divide_negative_numbers() {
    let pool = setup_pool().await;
    let app = test::init_service(
        App::new()
            .app_data(web::Data::new(pool))
            .configure(routes::configure),
    )
    .await;

    let req = test::TestRequest::post()
        .uri("/divide")
        .set_json(serde_json::json!({"a": -9.0, "b": -3.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;

    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 3.0);
}
