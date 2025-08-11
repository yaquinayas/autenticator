use actix_web::web;
use crate::handlers::auth::{register, login, me};

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .service(login)
            .service(register)
            .service(me) // Adding the me endpoint to the auth scope
    );
}