use jsonwebtoken::{encode, Header,EncodingKey};
use std::env;
use chrono::{Utc, Duration};

use crate::models::user::Claims;

pub fn create_jwt(username: &str) -> Result<String, jsonwebtoken::errors::Error> {
    let secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");

    let expiration = Utc::now()
        .checked_add_signed(Duration::minutes(60))
        .expect("valid timestamp")
        .timestamp() as usize;
    let claims = Claims {
        sub: username.to_owned(),
        exp: expiration,
    };
    encode(&Header::default(), &claims, &EncodingKey::from_secret(secret.as_ref()))
}