use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    /// HMAC secret used to sign session tokens issued by this server.
    pub jwt_secret: String,
    /// Google OAuth client IDs (iOS / Android / web) accepted as ID-token audiences.
    pub google_client_ids: Vec<String>,
    /// Enables `POST /v1/auth/dev`, which logs in without Google. Never enable in production.
    pub dev_auth: bool,
    pub token_ttl_days: i64,
    /// Only accounts in the `allowed_emails` table may sign in or use the API.
    pub restrict_access: bool,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let jwt_secret = env::var("JWT_SECRET").map_err(|_| "JWT_SECRET must be set")?;
        if jwt_secret.len() < 32 {
            return Err("JWT_SECRET must be at least 32 characters".into());
        }
        let google_client_ids = env::var("GOOGLE_CLIENT_IDS")
            .unwrap_or_default()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        let dev_auth = env::var("DEV_AUTH").is_ok_and(|v| v == "true" || v == "1");
        let restrict_access = env::var("RESTRICT_ACCESS").is_ok_and(|v| v == "true" || v == "1");
        let token_ttl_days = env::var("TOKEN_TTL_DAYS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(30);
        Ok(Self {
            jwt_secret,
            google_client_ids,
            dev_auth,
            token_ttl_days,
            restrict_access,
        })
    }
}
