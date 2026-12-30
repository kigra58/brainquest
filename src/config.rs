use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub bind_addr: String,
    pub database_url: String,
    pub production: bool,
    pub default_timezone: chrono_tz::Tz,
    pub base_url: String,
    pub hint_penalty_xp: i64,
    pub level_step_growth: i64,
    pub trust_proxy: bool,
    /// STUN or TURN addresses used to connect calls across networks.
    pub ice_servers: Vec<String>,
    pub turn_username: String,
    pub turn_credential: String,
}

fn var(key: &str, default: &str) -> String {
    env::var(key).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| default.to_string())
}

impl Config {
    /// The call servers in the form the browser expects.
    pub fn ice(&self) -> serde_json::Value {
        if self.ice_servers.is_empty() {
            serde_json::json!([])
        } else {
            serde_json::json!([{"urls": self.ice_servers, "username": self.turn_username,
                                "credential": self.turn_credential}])
        }
    }

    pub fn from_env() -> Self {
        Self {
            bind_addr: var("BIND_ADDR", "127.0.0.1:3000"),
            database_url: var("DATABASE_URL", "sqlite://data/brainquest.db"),
            production: var("APP_ENV", "development") == "production",
            default_timezone: var("APP_TIMEZONE", "UTC").parse().unwrap_or(chrono_tz::UTC),
            base_url: var("BASE_URL", "http://localhost:3000"),
            hint_penalty_xp: var("HINT_PENALTY_XP", "3").parse().unwrap_or(3),
            level_step_growth: var("LEVEL_STEP_GROWTH", "100").parse().unwrap_or(100),
            trust_proxy: var("TRUST_PROXY", "false") == "true",
            ice_servers: var("ICE_SERVERS", "")
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect(),
            turn_username: var("TURN_USERNAME", ""),
            turn_credential: var("TURN_CREDENTIAL", ""),
        }
    }
}
