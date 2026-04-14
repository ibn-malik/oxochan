use std::{
    net::{IpAddr, SocketAddr},
    str::FromStr as _,
};

use serde::Deserialize;
use sqlx::sqlite::SqliteConnectOptions;

#[derive(Debug, Deserialize)]
pub(crate) struct Config {
    pub(crate) server: ServerConfig,
    #[allow(dead_code)]
    pub(crate) database: DatabaseConfig,
}

#[derive(Debug, Deserialize)]
pub(crate) struct ServerConfig {
    pub(crate) host: IpAddr,
    pub(crate) port: u16,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DatabaseConfig {
    #[serde(deserialize_with = "deserialize_connect_options")]
    #[allow(dead_code)]
    pub(crate) url: SqliteConnectOptions,
}

impl Config {
    pub(crate) fn load() -> Result<Self, config::ConfigError> {
        let file = config::File::with_name("config.example.toml").required(false);
        let env = config::Environment::with_prefix("APP").separator("__");
        let builder = config::Config::builder().add_source(file).add_source(env);

        builder.build()?.try_deserialize()
    }
}

impl ServerConfig {
    pub(crate) fn addr(&self) -> SocketAddr {
        SocketAddr::from((self.host, self.port))
    }
}

fn deserialize_connect_options<'de, D>(de: D) -> Result<SqliteConnectOptions, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let s = String::deserialize(de)?;

    SqliteConnectOptions::from_str(&s).map_err(serde::de::Error::custom)
}
