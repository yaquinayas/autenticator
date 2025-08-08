use actix_web::{post, web, HttpResponse, Responder};
use crate::models::user::LoginRequest;
use crate::utils::jwt::create_jwt;

#[post("/login")]
pub async fn login(credentials: web::Json<LoginRequest>) -> impl Responder {
    // Autenticación falsa
    if credentials.username == "admin" && credentials.password == "1234" {
        match create_jwt(&credentials.username) {
            Ok(token) => HttpResponse::Ok().json(serde_json::json!({ "token": token })),
            Err(_) => HttpResponse::InternalServerError().finish(),
        }
    } else {
        HttpResponse::Unauthorized().body("Invalid credentials")
    }
}