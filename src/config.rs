use serde::Deserialize;
use std::env;

#[derive(Debug, serde::Deserialize, Clone)]
pub struct JwtKeyConfig {
    pub private_pem_path: String,
    pub public_pem_path: String,
    pub kid: String,
    pub alg: String,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub app_host: String,
    pub app_port: u16,
    pub database_url: String,
    pub jwt_expiration_seconds: i64,
    pub jwt_refresh_expiration_seconds: i64,
    pub service_name: String,
    pub login_max_failed_attempts: i32,
    pub login_lock_seconds: i64,
    //pub jwt_secret: String,
    pub jwt_keys: JwtKeyConfig,
}

impl AppConfig {
    pub fn from_env() -> Self {
        dotenv::dotenv().ok();
        Self {
            app_host: env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".into()),
            app_port: env::var("APP_PORT")
                .unwrap_or_else(|_| "8080".into())
                .parse()
                .expect("APP_PORT must be a number"),
            database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
            jwt_keys: JwtKeyConfig {
                private_pem_path: env::var("JWT_PRIVATE_PEM_PATH")
                    .expect("JWT_PRIVATE_PEM_PATH must be set"),
                public_pem_path: env::var("JWT_PUBLIC_PEM_PATH")
                    .expect("JWT_PUBLIC_PEM_PATH must be set"),
                kid: env::var("JWT_KID").unwrap_or_else(|_| "default_kid".into()),
                alg: env::var("JWT_ALG").unwrap_or_else(|_| "RS256".into()),
            },
            //jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
            jwt_expiration_seconds: env::var("JWT_EXP_SECONDS")
                .unwrap_or_else(|_| "3600".into())
                .parse()
                .expect("JWT_EXPIRATION must be a number"),
            jwt_refresh_expiration_seconds: env::var("JWT_REF_EXP_SECONDS")
                .unwrap_or_else(|_| "604800".into())
                .parse()
                .expect("JWT_REF_EXP_SECONDS must be a number"),
            service_name: env::var("SERVICE_NAME").unwrap_or_else(|_| "authService".into()),
            login_max_failed_attempts: env::var("LOGIN_MAX_FAILED_ATTEMPTS")
                .unwrap_or_else(|_| "5".into())
                .parse()
                .expect("LOGIN_MAX_FAILED_ATTEMPTS must be a number"),
            login_lock_seconds: env::var("LOGIN_LOCK_SECONDS")
                .unwrap_or_else(|_| "900".into())
                .parse()
                .expect("LOGIN_LOCK_SECONDS must be a number"),
        }
    }
}

/* Usando development.toml
impl AppConfig {
    pub fn load_config() -> Result<Self, config::ConfigError> {
        let settings = config::Config::builder()
            .add_source(config::File::with_name("Development"))
            .build()?;

        settings.try_deserialize()
    }
} */
