use actix_web::web;
use crate::handlers::auth::{register, login};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(register);
    cfg.service(login);
}