//mod app_config;
mod handlers;
mod routes;
mod config;
mod models;
mod utils;

use actix_web::{App, HttpServer,web};
use dotenv::dotenv;
use std::env;
use crate::routes::auth::auth_routes;
//use config::AppConfig;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    //let cfg = AppConfig::load_config().expect("Failed to load configuration");
    dotenv().ok();
    let port_str = std::env::var("PORT").unwrap_or_else(|_| "8080".to_string());
    let port: u16 = port_str.parse().expect("PORT must be a valid number");
    println!(
        "Starting server on http://localhost:{}",
        port
    );
    
    HttpServer::new(move|| {
        App::new()
            
            .configure(auth_routes)
    })
    .bind(("127.0.0.1",port))?
    .run()
    .await
}

