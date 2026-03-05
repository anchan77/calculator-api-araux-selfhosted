//! Calculator API — a simple REST API for arithmetic operations.

mod core;
mod models;
mod routes;

use actix_web::{App, HttpServer};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8000);

    println!("Starting Calculator API on 0.0.0.0:{port}");

    HttpServer::new(|| App::new().configure(routes::configure))
        .bind(("0.0.0.0", port))?
        .run()
        .await
}
