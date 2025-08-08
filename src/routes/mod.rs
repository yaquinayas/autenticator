pub mod health;
pub mod auth;

use actix_web::web;

pub fn init(cfg: &mut web::ServiceConfig) {
    cfg.service(health::routes());
}