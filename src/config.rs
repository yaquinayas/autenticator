use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct AppConfig {
    pub address: String,
    pub service_name: String,
}

impl AppConfig {
    pub fn load_config() -> Result<Self, config::ConfigError> {
        let settings = config::Config::builder()
            .add_source(config::File::with_name("Development"))
            .build()?;

        settings.try_deserialize()
    }
}