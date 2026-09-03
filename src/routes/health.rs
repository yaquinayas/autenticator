use crate::handlers::health::ping;
use actix_web::web;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(ping);
}
