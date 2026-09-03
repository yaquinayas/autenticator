use actix_web::{HttpResponse, Responder, get};

#[get("/ping")]
pub async fn ping() -> Result<impl Responder, actix_web::Error> {
    Ok(HttpResponse::Ok().body("pong"))
}
