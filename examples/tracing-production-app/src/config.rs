use anyhow::Context;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct AppSettings {
    pub server: ServerSettings,
    pub application: ApplicationSettings,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerSettings {
    pub host: String,
    pub port: u16,
    pub request_timeout_secs: u64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ApplicationSettings {
    pub name: String,
    pub environment: String,
    pub instance_id: String,
    pub public_url: String,
}

impl AppSettings {
    pub fn load() -> anyhow::Result<Self> {
        let config = config::Config::builder()
            .add_source(config::File::with_name("config/default").required(false))
            .add_source(config::File::with_name("config/development").required(false))
            .add_source(config::File::with_name("config/production").required(false))
            .add_source(
                config::Environment::with_prefix("APP")
                    .separator("__")
                    .try_parsing(true),
            )
            .set_default("server.host", "0.0.0.0")?
            .set_default("server.port", 8080)?
            .set_default("server.request_timeout_secs", 30)?
            .set_default("application.name", "tracing-production-app")?
            .set_default("application.environment", "development")?
            .set_default("application.instance_id", "tracing-book-demo-1")?
            .set_default("application.public_url", "http://127.0.0.1:8080")?
            .build()
            .with_context(|| "Failed to build configuration")?;
        Ok(config
            .try_deserialize()
            .with_context(|| "Failed to deserialize configuration")?)
    }
}
