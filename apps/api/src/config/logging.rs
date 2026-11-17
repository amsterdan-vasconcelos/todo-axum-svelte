use super::ConfigError;
use tracing::level_filters::LevelFilter;
use tracing_subscriber::EnvFilter;

#[derive(Debug)]
pub(crate) struct LoggingConfig {
    pub(crate) filter: EnvFilter,
}

impl LoggingConfig {
    pub(super) fn from_value(value: Option<String>) -> Result<Self, ConfigError> {
        let filter = EnvFilter::builder()
            .with_default_directive(LevelFilter::INFO.into())
            .parse(value.unwrap_or_default())
            .map_err(ConfigError::Logging)?;
        Ok(Self { filter })
    }
}
