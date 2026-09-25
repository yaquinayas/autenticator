use crate::handlers::auth::{jwks, login, logout, me, refresh, register};
use actix_web::web;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("/api")
            .service(login)
            .service(refresh)
            .service(logout)
            .service(register)
            .service(me) // Adding the me endpoint to the auth scope
            .service(jwks)
            .configure(crate::routes::admin::config), // Adding the jwks endpoint to the auth scope
    );
}
