use actix_web::{web, dev::Payload, HttpRequest, Error, FromRequest};
use futures::future::{ready, Ready};
use serde::{Deserialize, Serialize};

use crate::utils::jwt::verify_jwt_rs256;
use crate::config::AppConfig;


#[derive(Debug,Serialize, Deserialize)]
pub struct AuthUser{
    pub user_id: String,
    pub email: String,
    pub role_id: Vec<String>,
}

impl FromRequest for AuthUser {
    type Error = Error;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload)-> Self::Future {
        let cfg = req.app_data::<web::Data<AppConfig>>()
        .expect("AppConfig missing")
        .get_ref();
    
        let auth_header = match req.headers().get("Authorization"){
            Some(h) => h.to_str().unwrap_or(""),
            None => return ready(Err(actix_web::error::ErrorUnauthorized("Missing Authorization header"))),
        };

        let token = match auth_header.strip_prefix("Bearer ") {
            Some(t) => t,
            None => return ready(Err(actix_web::error::ErrorUnauthorized("Invalid Authorization header format"))),
        };
        tracing::info!("Verifying token: {}", token);
        match verify_jwt_rs256(token){
            Ok(claims) => {
                ready(Ok(AuthUser{
                    user_id: claims.claims.sub,
                    role_id: claims.claims.perms,
                    email: claims.claims.email
                    
                }))
            }
            Err(_) => ready(Err(actix_web::error::ErrorUnauthorized("Invalid or expired token"))),
        }
    
    }


}