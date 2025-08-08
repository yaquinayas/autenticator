pub mod env;
pub mod settings;

use config::{Config, ConfigError, File};
use env::RunEnvironment;
use settings::AppConfig;

pub fn load_config() -> Result<AppConfig, ConfigError> {
    let environment = RunEnvironment::from_env();

    let builder = Config::builder()
        .add_source(File::with_name("development.toml").required(false))
        .add_source(File::with_name(&format!("{}.toml", environment.as_str())))
        .add_source(config::Environment::with_prefix("APP").separator("__"));

    builder.build()?.try_deserialize()
}