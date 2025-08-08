use actix_web::{Responder, HttpResponse};

pub async fn ping() -> impl Responder {
    HttpResponse::Ok().body("pong")
}