//! Integration tests for the Calculator API arithmetic endpoints.

use actix_web::{test, App};
use serde_json::{json, Value};

use calculator_api::routes;

/// Helper macro to set up a test service and make a JSON POST request.
macro_rules! post_json {
    ($uri:expr, $body:expr) => {{
        let app = test::init_service(App::new().configure(routes::configure)).await;
        let req = test::TestRequest::post()
            .uri($uri)
            .set_json($body)
            .to_request();
        test::call_service(&app, req).await
    }};
}

// ---------------------------------------------------------------------------
// POST /add
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn test_add_positive_numbers() {
    let resp = post_json!("/add", json!({"a": 2.0, "b": 3.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 5.0);
}

#[actix_web::test]
async fn test_add_negative_numbers() {
    let resp = post_json!("/add", json!({"a": -10.0, "b": -5.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], -15.0);
}

#[actix_web::test]
async fn test_add_with_zero() {
    let resp = post_json!("/add", json!({"a": 0.0, "b": 7.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 7.0);
}

// ---------------------------------------------------------------------------
// POST /subtract
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn test_subtract_positive_numbers() {
    let resp = post_json!("/subtract", json!({"a": 10.0, "b": 4.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 6.0);
}

#[actix_web::test]
async fn test_subtract_resulting_negative() {
    let resp = post_json!("/subtract", json!({"a": 3.0, "b": 10.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], -7.0);
}

#[actix_web::test]
async fn test_subtract_equal_numbers() {
    let resp = post_json!("/subtract", json!({"a": 5.0, "b": 5.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 0.0);
}

// ---------------------------------------------------------------------------
// POST /multiply
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn test_multiply_positive_numbers() {
    let resp = post_json!("/multiply", json!({"a": 6.0, "b": 7.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 42.0);
}

#[actix_web::test]
async fn test_multiply_with_zero() {
    let resp = post_json!("/multiply", json!({"a": 100.0, "b": 0.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 0.0);
}

#[actix_web::test]
async fn test_multiply_negative_numbers() {
    let resp = post_json!("/multiply", json!({"a": -3.0, "b": -4.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 12.0);
}

// ---------------------------------------------------------------------------
// POST /divide
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn test_divide_positive_numbers() {
    let resp = post_json!("/divide", json!({"a": 15.0, "b": 4.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 3.75);
}

#[actix_web::test]
async fn test_divide_with_integer_result() {
    let resp = post_json!("/divide", json!({"a": 10.0, "b": 2.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 5.0);
}

#[actix_web::test]
async fn test_divide_negative_numbers() {
    let resp = post_json!("/divide", json!({"a": -10.0, "b": -2.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 5.0);
}

#[actix_web::test]
async fn test_divide_by_zero_returns_400() {
    let resp = post_json!("/divide", json!({"a": 5.0, "b": 0.0}));
    assert_eq!(resp.status(), 400);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["detail"], "Cannot divide by zero");
}

#[actix_web::test]
async fn test_divide_zero_numerator() {
    let resp = post_json!("/divide", json!({"a": 0.0, "b": 5.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 0.0);
}

// ---------------------------------------------------------------------------
// Edge cases: decimal precision and large numbers
// ---------------------------------------------------------------------------

#[actix_web::test]
async fn test_add_decimal_precision() {
    let resp = post_json!("/add", json!({"a": 0.1, "b": 0.2}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    // IEEE 754: 0.1 + 0.2 ≈ 0.30000000000000004 — matches Python behavior
    let result = body["result"].as_f64().unwrap();
    assert!((result - 0.30000000000000004).abs() < f64::EPSILON);
}

#[actix_web::test]
async fn test_multiply_large_numbers() {
    let resp = post_json!("/multiply", json!({"a": 1000000.0, "b": 1000000.0}));
    assert_eq!(resp.status(), 200);
    let body: Value = test::read_body_json(resp).await;
    assert_eq!(body["result"], 1000000000000.0);
}
