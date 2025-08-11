pub mod health;
pub mod auth;

use actix_web::web;

pub fn init(cfg: &mut web::ServiceConfig) {
    println!("Routes initialized");
    cfg.service(
        web::scope("/auth")
            .configure(auth::config)
    );
    cfg.service(
        web::scope("/health")
            .configure(health::config)
    );
    
    
}