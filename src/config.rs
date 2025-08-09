use serde::Deserialize;
use std::env;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub app_host: String,
    pub app_port: u16,
    pub database_url: String,
    pub jwt_expiration_seconds: i64,
    pub jwt_secret: String,
}

impl AppConfig  {
    pub fn from_env() -> Self {
    dotenv::dotenv().ok();
    Self{
        app_host: env::var("APP_HOST").unwrap_or_else(|_|"127.0.0.1".into()),
        app_port: env::var("APP_PORT").unwrap_or_else(|_|"8080".into()).parse().expect("APP_PORT must be a number"),
        database_url: env::var("DATABASE_URL").expect("DATABASE_URL must be set"),
        jwt_secret: env::var("JWT_SECRET").expect("JWT_SECRET must be set"),
        jwt_expiration_seconds: env::var("JWT_EXP_SECONDS").unwrap_or_else(|_|"3600".into()).parse().expect("JWT_EXPIRATION must be a number"),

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