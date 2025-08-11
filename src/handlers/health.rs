
use actix_web::{web, get, Responder, HttpResponse};

#[get("/ping")]
pub async fn ping() -> Result <impl Responder, actix_web::Error> {
    Ok(HttpResponse::Ok().body("pong"))
}