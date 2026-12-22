use std::env;
use std::net::SocketAddr;
use std::path::PathBuf;

use axum::http::{HeaderName, HeaderValue};
use thiserror::Error;

#[derive(Clone, Debug)]
pub struct ServerConfiguration {
    pub database_url: String,
    pub listen_address: SocketAddr,
    pub allowed_origins: Vec<HeaderValue>,
    pub content_folder: PathBuf,
    pub client_address_header: Option<HeaderName>,
}

#[derive(Debug, Error)]
pub enum ConfigurationError {
    #[error("The environment variable {name} is missing")]
    Missing { name: &'static str },
    #[error("The environment variable {name} cannot be \"{value}\"")]
    Invalid { name: &'static str, value: String },
}

impl ServerConfiguration {
    const DATABASE_URL: &'static str = "DATABASE_URL";
    const LISTEN_ADDRESS: &'static str = "LISTEN_ADDRESS";
    const ALLOWED_ORIGINS: &'static str = "ALLOWED_ORIGINS";
    const CONTENT_FOLDER: &'static str = "CONTENT_FOLDER";
    const CLIENT_ADDRESS_HEADER: &'static str = "CLIENT_ADDRESS_HEADER";
    const ORIGIN_SEPARATOR: char = ',';

    pub fn from_environment() -> Result<ServerConfiguration, ConfigurationError> {
        let mut allowed_origins: Vec<HeaderValue> = Vec::new();
        let origins_text: String =
            ServerConfiguration::require(ServerConfiguration::ALLOWED_ORIGINS)?;
        for origin in origins_text.split(ServerConfiguration::ORIGIN_SEPARATOR) {
            allowed_origins.push(ServerConfiguration::parse(
                ServerConfiguration::ALLOWED_ORIGINS,
                origin.trim(),
            )?);
        }

        let client_address_header: Option<HeaderName> =
            match env::var(ServerConfiguration::CLIENT_ADDRESS_HEADER) {
                Ok(name) if !name.is_empty() => Some(ServerConfiguration::parse(
                    ServerConfiguration::CLIENT_ADDRESS_HEADER,
                    &name,
                )?),
                _ => None,
            };

        Ok(ServerConfiguration {
            database_url: ServerConfiguration::require(ServerConfiguration::DATABASE_URL)?,
            listen_address: ServerConfiguration::parse(
                ServerConfiguration::LISTEN_ADDRESS,
                &ServerConfiguration::require(ServerConfiguration::LISTEN_ADDRESS)?,
            )?,
            allowed_origins,
            content_folder: PathBuf::from(ServerConfiguration::require(
                ServerConfiguration::CONTENT_FOLDER,
            )?),
            client_address_header,
        })
    }

    fn require(name: &'static str) -> Result<String, ConfigurationError> {
        env::var(name).map_err(|_| ConfigurationError::Missing { name })
    }

    fn parse<TValue: std::str::FromStr>(
        name: &'static str,
        value: &str,
    ) -> Result<TValue, ConfigurationError> {
        value
            .parse::<TValue>()
            .map_err(|_| ConfigurationError::Invalid {
                name,
                value: value.to_string(),
            })
    }
}
