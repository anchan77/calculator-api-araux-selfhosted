/// Integration tests for calculator API arithmetic endpoints.

use actix_web::{test, App};
use serde_json::json;

// Import the crate's modules
use calculator_api::routes;

/// Helper to create a test app with all arithmetic routes configured.
async fn test_app() -> impl actix_web::dev::Service<
    actix_http::Request,
    Response = actix_web::dev::ServiceResponse,
    Error = actix_web::Error,
> {
    test::init_service(App::new().configure(routes::configure)).await
}

// =============================================================================
// POST /add
// =============================================================================

#[actix_web::test]
async fn test_add_positive_numbers() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/add")
        .set_json(json!({"a": 5.0, "b": 3.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 8.0);
}

#[actix_web::test]
async fn test_add_negative_numbers() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/add")
        .set_json(json!({"a": -2.0, "b": -3.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], -5.0);
}

#[actix_web::test]
async fn test_add_with_zero() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/add")
        .set_json(json!({"a": 7.0, "b": 0.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 7.0);
}

// =============================================================================
// POST /subtract
// =============================================================================

#[actix_web::test]
async fn test_subtract_positive_numbers() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/subtract")
        .set_json(json!({"a": 10.0, "b": 4.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 6.0);
}

#[actix_web::test]
async fn test_subtract_negative_result() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/subtract")
        .set_json(json!({"a": 3.0, "b": 7.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], -4.0);
}

// =============================================================================
// POST /multiply
// =============================================================================

#[actix_web::test]
async fn test_multiply_positive_numbers() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/multiply")
        .set_json(json!({"a": 7.0, "b": 6.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 42.0);
}

#[actix_web::test]
async fn test_multiply_with_zero() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/multiply")
        .set_json(json!({"a": 100.0, "b": 0.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 0.0);
}

#[actix_web::test]
async fn test_multiply_negative_numbers() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/multiply")
        .set_json(json!({"a": -3.0, "b": -4.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 12.0);
}

// =============================================================================
// POST /divide
// =============================================================================

#[actix_web::test]
async fn test_divide_positive_numbers() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/divide")
        .set_json(json!({"a": 10.0, "b": 2.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 5.0);
}

#[actix_web::test]
async fn test_divide_fractional_result() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/divide")
        .set_json(json!({"a": 7.0, "b": 2.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 3.5);
}

#[actix_web::test]
async fn test_divide_by_zero_returns_400() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/divide")
        .set_json(json!({"a": 10.0, "b": 0.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 400);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["detail"], "Cannot divide by zero");
}

#[actix_web::test]
async fn test_divide_zero_by_nonzero() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/divide")
        .set_json(json!({"a": 0.0, "b": 5.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 200);
    let body: serde_json::Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 0.0);
}

// =============================================================================
// Error cases: bad request body
// =============================================================================

#[actix_web::test]
async fn test_add_missing_field_returns_400() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/add")
        .set_json(json!({"a": 5.0}))
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 400);
}

#[actix_web::test]
async fn test_add_invalid_json_returns_400() {
    let app = test_app().await;
    let req = test::TestRequest::post()
        .uri("/add")
        .insert_header(("Content-Type", "application/json"))
        .set_payload("not json")
        .to_request();
    let resp = test::call_service(&app, req).await;
    assert_eq!(resp.status(), 400);
}
