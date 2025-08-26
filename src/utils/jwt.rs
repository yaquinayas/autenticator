use jsonwebtoken::{encode, decode, Header, Algorithm, Validation, EncodingKey, DecodingKey};
use serde::{Deserialize, Serialize};
use chrono::{Utc, Duration};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub email: String,
    pub sub: String,
    pub exp: usize,
    pub perms: Vec<String>,
}

pub fn create_jwt(secret: &str, user_id: &str, perms:&[String], email:&str, expire_seconds:i64) -> Result<String, jsonwebtoken::errors::Error> {
    let exp = (Utc::now()+ Duration::seconds(expire_seconds)).timestamp() as usize;
    
    let claims = Claims {
        email: email.to_string(),
        sub: user_id.to_string(),
        perms: perms.to_vec(),
        exp,
    };
    encode(&Header::new(Algorithm::HS256), &claims, &EncodingKey::from_secret(secret.as_ref()))
    
}

pub fn decode_jwt(secret: &str, token: &str)-> Result<Claims, jsonwebtoken::errors::Error> {
    let token_data =decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::new(Algorithm::HS256),
    )?;
    Ok(token_data.claims)
}