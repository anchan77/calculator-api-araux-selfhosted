//! Calculator API — application entry point.
//!
//! Parses configuration from environment variables, initializes the database,
//! and starts the Actix-web HTTP server.

mod core;
mod db;
mod models;
mod routes;

use actix_web::{middleware, web, App, HttpServer};
use log::info;

/// Default values for configuration.
const DEFAULT_DATABASE_URL: &str = "sqlite:calculator.db?mode=rwc";
const DEFAULT_HOST: &str = "0.0.0.0";
const DEFAULT_PORT: u16 = 8000;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logging.
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info"));

    // Read configuration from environment variables with defaults.
    let database_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| DEFAULT_DATABASE_URL.to_string());
    let host = std::env::var("HOST").unwrap_or_else(|_| DEFAULT_HOST.to_string());
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(DEFAULT_PORT);

    // Create the database connection pool.
    let pool = db::create_pool(&database_url)
        .await
        .expect("Failed to create database pool");

    // Run schema initialization.
    db::init_schema(&pool)
        .await
        .expect("Failed to initialize database schema");

    info!("Starting server on {host}:{port}");

    let bind_addr = format!("{host}:{port}");

    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(middleware::Logger::default())
            .configure(routes::configure)
    })
    .bind(&bind_addr)?
    .run()
    .await
}
