pub mod admin;
pub mod auth;
pub mod health;

use actix_web::web;

pub fn init(cfg: &mut web::ServiceConfig) {
    println!("Routes initialized");
    cfg.service(web::scope("/auth").configure(auth::config));
    cfg.service(web::scope("/health").configure(health::config));
}
