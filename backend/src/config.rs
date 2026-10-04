use std::{env, net::SocketAddr};

pub struct Config {
    pub bind_addr: SocketAddr,
    pub database_url: String,
    pub redis_url: String,
    pub tatum_rpc_api_key: Option<String>,
}

impl Config {
    pub fn from_env() -> Result<Self, &'static str> {
        let bind_addr = match env::var("BIND_ADDR") {
            Ok(value) => value,
            Err(env::VarError::NotPresent) => "127.0.0.1:3000".into(),
            Err(_) => return Err("BIND_ADDR must be valid text"),
        };
        Ok(Self {
            bind_addr: bind_addr
                .parse()
                .map_err(|_| "BIND_ADDR must be an IP address and port")?,
            database_url: required("DATABASE_URL")?,
            redis_url: required("REDIS_URL")?,
            tatum_rpc_api_key: env::var("TATUM_RPC_API_KEY")
                .ok()
                .filter(|value| !value.is_empty()),
        })
    }
}

fn required(name: &str) -> Result<String, &'static str> {
    env::var(name)
        .ok()
        .filter(|value| !value.trim().is_empty())
        .ok_or("DATABASE_URL and REDIS_URL must both be configured")
}
