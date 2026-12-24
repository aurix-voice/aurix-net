use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

use crate::error::{NetError, Result};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NetConfig {
    pub server: ServerConfig,
    pub transport: TransportConfig,
    pub database: DatabaseConfig,
    pub redis: RedisConfig,
    pub auth: AuthConfig,
    pub limits: LimitsConfig,
    #[serde(default)]
    pub retention: RetentionConfig,
}

/// How long closed rows stay in Postgres before the hourly janitor deletes them (0 = keep forever).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetentionConfig {
    #[serde(default = "d_closed_rooms_days")]
    pub closed_rooms_days: u32,
    #[serde(default = "d_audit_days")]
    pub audit_days: u32,
    /// Billing rows (`usage_hours`); keep well past your invoicing window.
    #[serde(default = "d_usage_days")]
    pub usage_days: u32,
    /// Webhook delivery log rows.
    #[serde(default = "d_webhook_deliveries_days")]
    pub webhook_deliveries_days: u32,
}

fn d_webhook_deliveries_days() -> u32 {
    7
}

impl Default for RetentionConfig {
    fn default() -> Self {
        Self {
            closed_rooms_days: d_closed_rooms_days(),
            audit_days: d_audit_days(),
            usage_days: d_usage_days(),
            webhook_deliveries_days: d_webhook_deliveries_days(),
        }
    }
}

fn d_closed_rooms_days() -> u32 {
    7
}
fn d_audit_days() -> u32 {
    90
}
fn d_usage_days() -> u32 {
    400
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub environment: String,
    pub region: String,
    pub node_id: Option<String>,
    pub http_addr: SocketAddr,
    /// Hostname clients use to reach this node's data port.
    pub public_host: String,
    /// Public HTTP(S) base URL advertised to clients and other nodes (`/v1/regions` endpoints,
    /// `room_elsewhere` redirects). Default `http://{public_host}:{http_addr port}`; set it when a
    /// reverse proxy terminates TLS, e.g. `https://eu-central.net.example.com`.
    #[serde(default)]
    pub public_url: Option<String>,
    pub heartbeat_secs: u64,
    /// How long a node told to stop may take over the requests under way, handing its rooms
    /// off and the webhooks it owes, before it exits with the rest undone.
    pub shutdown_secs: u64,
    /// Reverse proxies whose `X-Forwarded-For` is trusted (IPs or CIDRs). Empty = use the
    /// TCP peer address for every per-IP limit.
    #[serde(default)]
    pub trusted_proxies: Vec<String>,
    /// Bearer token for `GET /metrics`; empty leaves it open (bind it to a private interface).
    #[serde(default)]
    pub metrics_token: String,
    /// Browser origins allowed on the HTTP API (`https://game.example.com`). Empty = any
    /// origin (fine for development; production should list the game's origins).
    #[serde(default)]
    pub allowed_origins: Vec<String>,
    /// `text` (default, human-readable) or `json` (one event per line for log shippers).
    #[serde(default = "d_log_format")]
    pub log_format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransportConfig {
    pub quic_addr: SocketAddr,
    /// PEM certificate chain; when empty a self-signed certificate is generated at start.
    pub cert_pem: Option<String>,
    pub key_pem: Option<String>,
    pub idle_timeout_ms: u64,
    pub keep_alive_ms: u64,
    pub ws_tunnel: bool,
    /// WebTransport (HTTP/3) endpoint for browsers; None disables it.
    #[serde(default)]
    pub webtransport_addr: Option<SocketAddr>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub run_migrations: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisConfig {
    /// `redis://` or `rediss://` (TLS) URL, password included (`rediss://:pw@host:6379/`).
    pub url: String,
    /// Optional PEM file with the CA that signed the Redis server certificate (private CAs);
    /// empty = WebPKI roots.
    #[serde(default)]
    pub ca_cert: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    /// HS256 secret for join grants and data tickets. Required outside `development`.
    pub grant_secret: String,
    /// Previous `grant_secret` during a rotation: grants signed with it still verify, new grants
    /// use `grant_secret`. Drop it once `grant_ttl_secs` have passed since the switch.
    #[serde(default)]
    pub grant_secret_previous: Option<String>,
    pub grant_ttl_secs: u64,
    /// Static admin token for operator endpoints; empty disables them.
    pub admin_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LimitsConfig {
    pub max_players_per_room: u16,
    pub max_rooms_per_node: u32,
    pub max_events_per_sec_per_room: u32,
    pub max_events_per_sec_per_player: u32,
    pub max_event_bytes: usize,
    pub max_props_bytes: usize,
    pub max_player_props_bytes: usize,
    pub max_cached_events_per_room: usize,
    /// Concurrent control sessions and data connections per client IP.
    #[serde(default = "d_sessions_per_ip")]
    pub max_sessions_per_ip: u32,
    /// HTTP requests per second per IP (burst 2x).
    #[serde(default = "d_http_rps")]
    pub http_rps_per_ip: u32,
    /// New WebSocket connections per minute per IP.
    #[serde(default = "d_ws_connects")]
    pub ws_connects_per_min_per_ip: u32,
    /// Failed `auth` messages per minute per IP before the IP is refused.
    #[serde(default = "d_auth_failures")]
    pub auth_failures_per_min_per_ip: u32,
    /// Write calls (grants, rooms, tickets, keys, webhooks, modules) per second per API key.
    #[serde(default = "d_key_writes")]
    pub writes_per_sec_per_key: u32,
    /// Grant minting is every player login of the tenant's backend: its own, much higher budget.
    #[serde(default = "d_key_grants")]
    pub grants_per_sec_per_key: u32,
    /// Data frames the node cannot read that one player is told about per second; the rest
    /// are only counted.
    #[serde(default = "d_frame_errors")]
    pub frame_errors_per_sec_per_player: u32,
}

fn d_sessions_per_ip() -> u32 {
    512
}
fn d_http_rps() -> u32 {
    200
}
fn d_ws_connects() -> u32 {
    600
}
fn d_auth_failures() -> u32 {
    20
}
fn d_key_writes() -> u32 {
    20
}
fn d_key_grants() -> u32 {
    500
}
fn d_frame_errors() -> u32 {
    10
}
fn d_log_format() -> String {
    "text".into()
}

pub const DEFAULTS: &str = r#"
[server]
environment = "development"
region = "local"
http_addr = "127.0.0.1:8090"
public_host = "127.0.0.1"
heartbeat_secs = 30
shutdown_secs = 8
trusted_proxies = []
metrics_token = ""
allowed_origins = []
log_format = "text"

[transport]
quic_addr = "0.0.0.0:7000"
webtransport_addr = "0.0.0.0:7443"
idle_timeout_ms = 15000
keep_alive_ms = 5000
ws_tunnel = true

[database]
url = "postgres://aurix:aurix@127.0.0.1:5432/aurix_net"
max_connections = 16
run_migrations = true

[redis]
url = "redis://127.0.0.1:6379/"

[auth]
grant_secret = "dev-only-change-me-dev-only-change-me"
grant_ttl_secs = 3600
admin_token = ""

[limits]
max_players_per_room = 128
max_rooms_per_node = 2000
max_events_per_sec_per_room = 4000
max_events_per_sec_per_player = 120
max_event_bytes = 65536
max_props_bytes = 16384
max_player_props_bytes = 4096
max_cached_events_per_room = 1000
max_sessions_per_ip = 512
http_rps_per_ip = 200
ws_connects_per_min_per_ip = 600
auth_failures_per_min_per_ip = 20
writes_per_sec_per_key = 20
grants_per_sec_per_key = 500
frame_errors_per_sec_per_player = 10

[retention]
closed_rooms_days = 7
audit_days = 90
usage_days = 400
webhook_deliveries_days = 7
"#;

impl NetConfig {
    /// `NET__<SECTION>__<KEY>` variables whose section is not a config section: a typo such as
    /// `NET__DB__URL` would otherwise be ignored silently while the node keeps its defaults.
    pub fn unknown_env_keys() -> Vec<String> {
        const SECTIONS: [&str; 7] = [
            "server",
            "transport",
            "database",
            "redis",
            "auth",
            "limits",
            "retention",
        ];
        let mut names: Vec<String> = std::env::vars_os()
            .filter_map(|(k, _)| k.into_string().ok())
            .filter(|k| k.starts_with("NET__"))
            .filter(|k| {
                let section = k[5..].split("__").next().unwrap_or("").to_ascii_lowercase();
                !SECTIONS.contains(&section.as_str())
            })
            .collect();
        names.sort();
        names
    }

    /// Defaults, then optional TOML file, then `NET__SECTION__KEY` env vars.
    pub fn load(path: Option<&str>) -> Result<Self> {
        let mut builder = config::Config::builder()
            .add_source(config::File::from_str(DEFAULTS, config::FileFormat::Toml));
        if let Some(file) = path {
            builder = builder.add_source(config::File::with_name(file));
        }
        let cfg: NetConfig = builder
            .add_source(config::Environment::with_prefix("NET").separator("__"))
            .build()
            .map_err(|e| NetError::Config(e.to_string()))?
            .try_deserialize()
            .map_err(|e| NetError::Config(e.to_string()))?;
        cfg.validate()?;
        Ok(cfg)
    }

    fn validate(&self) -> Result<()> {
        if self.auth.grant_secret.is_empty() {
            return Err(NetError::Config(
                "auth.grant_secret must not be empty".into(),
            ));
        }
        if self.server.environment != "development"
            && (self.auth.grant_secret.len() < 32 || self.auth.grant_secret.starts_with("dev-only"))
        {
            return Err(NetError::Config(
                "auth.grant_secret must be a random string of 32+ bytes outside development".into(),
            ));
        }
        if let Some(prev) = self
            .auth
            .grant_secret_previous
            .as_deref()
            .filter(|p| !p.is_empty())
        {
            if self.server.environment != "development"
                && (prev.len() < 32 || prev.starts_with("dev-only"))
            {
                return Err(NetError::Config(
                    "auth.grant_secret_previous must be a random string of 32+ bytes outside development".into(),
                ));
            }
            if prev == self.auth.grant_secret {
                return Err(NetError::Config(
                    "auth.grant_secret_previous equals grant_secret: drop it".into(),
                ));
            }
        }
        for proxy in &self.server.trusted_proxies {
            if crate::ipnet::parse_net(proxy).is_none() {
                return Err(NetError::Config(format!(
                    "server.trusted_proxies: bad entry {proxy}"
                )));
            }
        }
        for (name, limit) in [
            ("http_rps_per_ip", self.limits.http_rps_per_ip),
            (
                "ws_connects_per_min_per_ip",
                self.limits.ws_connects_per_min_per_ip,
            ),
            (
                "auth_failures_per_min_per_ip",
                self.limits.auth_failures_per_min_per_ip,
            ),
            ("writes_per_sec_per_key", self.limits.writes_per_sec_per_key),
            ("grants_per_sec_per_key", self.limits.grants_per_sec_per_key),
        ] {
            if limit == 0 {
                return Err(NetError::Config(format!(
                    "limits.{name} must be at least 1"
                )));
            }
        }
        if self.limits.max_players_per_room == 0 || self.limits.max_players_per_room > 1024 {
            return Err(NetError::Config(
                "limits.max_players_per_room must be 1..=1024".into(),
            ));
        }
        if !matches!(self.server.log_format.as_str(), "text" | "json") {
            return Err(NetError::Config(
                "server.log_format must be \"text\" or \"json\"".into(),
            ));
        }
        if self.server.environment != "development" {
            let host = self.server.public_host.trim();
            let local = host.is_empty()
                || host == "localhost"
                || host
                    .parse::<std::net::IpAddr>()
                    .map(|ip| ip.is_loopback() || ip.is_unspecified())
                    .unwrap_or(false);
            if local {
                return Err(NetError::Config(
                    "server.public_host must be the node's reachable host name/IP outside development"
                        .into(),
                ));
            }
        }
        Ok(())
    }

    /// Settings that are legal but weaken a production node; the server logs them at start.
    pub fn production_warnings(&self) -> Vec<String> {
        let mut warnings = Vec::new();
        if self.server.environment == "development" {
            return warnings;
        }
        if self.server.metrics_token.is_empty() {
            warnings.push("server.metrics_token is empty: GET /metrics is public".into());
        }
        if self.server.allowed_origins.is_empty() {
            warnings.push(
                "server.allowed_origins is empty: any browser origin may call the HTTP API".into(),
            );
        }
        if self.auth.admin_token.is_empty() {
            warnings.push("auth.admin_token is empty: operator endpoints are disabled".into());
        }
        if self.database.url.contains("sslmode=disable") || !self.database.url.contains("sslmode=")
        {
            warnings
                .push("database.url without sslmode=require: use TLS or a private network".into());
        }
        if self.redis.url.starts_with("redis://") && !self.redis.url.contains('@') {
            warnings.push("redis.url without password or TLS (rediss://)".into());
        }
        warnings
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_load() {
        let config = NetConfig::load(None).unwrap();
        assert_eq!(config.server.environment, "development");
        assert_eq!(config.limits.max_players_per_room, 128);
    }

    #[test]
    fn production_rejects_loopback_public_host_and_warns() {
        let mut config = NetConfig::load(None).unwrap();
        config.server.environment = "production".into();
        config.auth.grant_secret = "x".repeat(40);
        assert!(config.validate().is_err());
        config.server.public_host = "node-a.net.example.com".into();
        assert!(config.validate().is_ok());
        let warnings = config.production_warnings();
        assert!(warnings.iter().any(|m| m.contains("metrics_token")));
        assert!(warnings.iter().any(|m| m.contains("allowed_origins")));
    }
}
