use actix_web::web;
use crate::handlers::health::ping;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(ping);
 }