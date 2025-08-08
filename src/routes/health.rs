use actix_web::web;
use crate::handlers::health;

pub fn routes() -> actix_web::Scope {
    web::scope("")
        .route("/ping", web::get().to(health::ping))
}