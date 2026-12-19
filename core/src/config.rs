//! Which hosts Delta knows about (~/.delta/config.json) and their tokens (the OS keychain only).

use std::fs;

use serde::{Deserialize, Serialize};

use crate::{Result, delta_dir};

const KEYCHAIN_SERVICE: &str = "delta";

#[derive(Serialize, Deserialize, Default)]
struct Config {
    hosts: Vec<String>,
}

#[derive(Serialize)]
pub struct HostStatus {
    pub host: String,
    pub has_token: bool,
}

/// github.com and gitlab.com, plus any host the user added.
pub fn hosts() -> Vec<HostStatus> {
    let mut hosts = vec!["github.com".to_string(), "gitlab.com".to_string()];
    for host in read_config().hosts {
        if !hosts.contains(&host) {
            hosts.push(host);
        }
    }
    hosts
        .into_iter()
        .map(|host| HostStatus { has_token: token(&host).is_some(), host })
        .collect()
}

pub fn token(host: &str) -> Option<String> {
    keychain_entry(host).ok()?.get_password().ok()
}

/// Save a token for a host. An empty token removes it.
pub fn set_token(host: &str, token: &str) -> Result<()> {
    let host = host.trim().to_lowercase();
    let entry = keychain_entry(&host)?;
    if token.trim().is_empty() {
        let _ = entry.delete_credential(); // already gone is fine
    } else {
        entry.set_password(token.trim()).map_err(|e| format!("Couldn't save the token: {e}"))?;
    }

    let mut config = read_config();
    if !config.hosts.contains(&host) {
        config.hosts.push(host);
        write_config(&config)?;
    }
    Ok(())
}

/// The error a source returns when the host has no token, or the token can't see the MR.
pub fn token_hint(host: &str) -> String {
    match token(host) {
        None => format!("No token for {host}. Add one in Delta → Settings."),
        Some(_) => format!("Check that your {host} token in Delta → Settings can read this repository."),
    }
}

fn keychain_entry(host: &str) -> Result<keyring::Entry> {
    keyring::Entry::new(KEYCHAIN_SERVICE, host).map_err(|e| format!("Keychain unavailable: {e}"))
}

fn read_config() -> Config {
    let path = delta_dir().join("config.json");
    fs::read_to_string(path)
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

fn write_config(config: &Config) -> Result<()> {
    fs::create_dir_all(delta_dir()).map_err(|e| e.to_string())?;
    let json = serde_json::to_string_pretty(config).map_err(|e| e.to_string())?;
    fs::write(delta_dir().join("config.json"), json).map_err(|e| e.to_string())
}
