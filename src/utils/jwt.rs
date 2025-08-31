use std::{fs, time::{SystemTime, UNIX_EPOCH, Duration}};

use base64::Engine;
use jsonwebtoken::{decode, encode, jwk, Algorithm, DecodingKey, EncodingKey, Header, Validation, TokenData};
use rsa::{signature::digest::Key, traits::PublicKeyParts};
use serde::{de, Deserialize, Serialize};
use chrono::{Utc};
use once_cell::sync::OnceCell;
use tokio::net;
use crate::config::AppConfig;

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub email: String,
    pub sub: String,
    pub exp: usize,
    pub perms: Vec<String>,
    pub iat: usize,
    pub iss: String,
    pub aud: String,
}
//-- key material (once time load) --
struct KeyBundle{
    enc: EncodingKey,
    dec: DecodingKey,
    kid: String,
    alg: Algorithm,
    //JWK in memory
    jwk_n: String,
    jwk_e: String, 
}
static KEYS: OnceCell<KeyBundle> = OnceCell::new();

fn now_ts() -> usize {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or(std::time::Duration::from_secs(0))
        .as_secs() as usize
}

pub fn init_keys(cfg:&AppConfig)-> anyhow::Result<()>{
    //carga PEMs
    let private_pem = fs::read(&cfg.jwt_keys.private_pem_path)?;
    let public_pem = fs::read(&cfg.jwt_keys.public_pem_path)?;
    //json web token keys
    let enc = EncodingKey::from_rsa_pem(&private_pem)?;
    let dec = DecodingKey::from_rsa_pem(&public_pem)?;
    //Extract n and e for JWK using rsa crate
    use rsa::pkcs8::DecodePublicKey;
    let pem_str = String::from_utf8(public_pem)?;
    let rsa_pub = rsa::RsaPublicKey::from_public_key_pem(&pem_str)?;
    let n_bytes = rsa_pub.n();
    let e_bytes = rsa_pub.e();
    let jwk_n = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(n_bytes.to_bytes_be());
    let jwk_e = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(e_bytes.to_bytes_be());
    

    let alg = Algorithm::RS256;

    KEYS.set(
        KeyBundle{
            enc,
            dec,
            kid: cfg.jwt_keys.kid.clone(),
            alg,
            jwk_n,
            jwk_e,
        }
    ).ok();
    Ok(())  
    

}

pub fn create_jwt_rs256(
    cfg: &AppConfig,
    user_id: &str,
    email: &str,
    perms: &[String],
) -> anyhow::Result<String>{
    let keys = KEYS.get().expect("Keys not initialized");
    let iat = now_ts();
    let exp = iat + (cfg.jwt_expiration_seconds as usize);

    let claims = Claims{
        sub: user_id.to_string(),
        email: email.to_string(),
        perms: perms.to_vec(),
        iat,
        exp,
        iss: cfg.service_name.clone(),
        aud: "auth_clients".to_string(),
    };

    let mut header = Header::new(keys.alg);
    header.kid = Some(keys.kid.clone());
    
    Ok(encode(&header, &claims, &keys.enc)?)
}

pub fn verify_jwt_rs256(token: &str)-> anyhow::Result<TokenData<Claims>>{
    let keys = KEYS.get().expect("Keys not initialized");
    let mut validation = Validation::new(keys.alg);
    validation.set_required_spec_claims(&["exp", "iat", "sub"]);
    validation.set_audience(&["auth_clients"]);
    let data = decode::<Claims>(token, &keys.dec, &validation)
    .map_err(|e| {
        eprintln!("JWT decode error: {:?}", e);
        e
    })?;
    
    Ok(data)
    
    
}

#[derive(Serialize)]
struct Jwk {
    kty: &'static str,
    kid: String,
    use_: &'static str,
    alg: String,
    n: String,
    e: String,
}
#[derive(Serialize)]
pub struct Jwks {
    keys: Vec<Jwk>,
}

pub fn current_jwks() -> Jwks {
    let keys = KEYS.get().expect("Keys not initialized");
    Jwks{
        keys: vec![
            Jwk{
                kty: "RSA",
                kid: keys.kid.clone(),
                use_: "sig",
                alg: "RS256".to_string(),
                n: keys.jwk_n.clone(),
                e: keys.jwk_e.clone(),
            }
        ]
    }
}