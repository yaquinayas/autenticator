//mod app_config;
mod config;
mod db;
mod errors;
mod handlers;
mod middleware;
mod models;
mod repository;
mod routes;
mod utils;

#[cfg(test)]
mod integration_tests;

use crate::db::db::init_pool;
use actix_cors::Cors;
use actix_web::{App, HttpServer, web};
use config::AppConfig;
use utils::jwt::init_keys;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    tracing_subscriber::fmt::init();
    let cfg = AppConfig::from_env();
    if let Err(e) = init_keys(&cfg) {
        eprintln!("Failed to init JWT keys: {e}");
        std::process::exit(1);
    }
    println!("Service: running on {}:{}", cfg.app_host, cfg.app_port);

    let pool = init_pool(&cfg.database_url)
        .await
        .expect("Failed to create database pool");

    let app_cfg = cfg.clone();
    let pool_data = web::Data::new(pool);
    let cfg_data = web::Data::new(app_cfg);
    let port = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse::<u16>().ok())
        .unwrap_or(cfg.app_port);

    HttpServer::new(move || {
        App::new()
            .wrap(
                Cors::default()
                    .allow_any_origin()
                    .allow_any_method()
                    .allow_any_header(),
            )
            .app_data(pool_data.clone())
            .app_data(cfg_data.clone())
            .app_data(errors::json_config())
            .app_data(errors::query_config())
            .app_data(errors::path_config())
            .configure(routes::init)
    })
    .bind(("0.0.0.0", port))?
    .run()
    .await
}
