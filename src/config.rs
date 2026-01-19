use std::env;

#[derive(Clone)]
pub struct Config {
    pub jwt_secret: String,
    pub jwt_issuer: Option<String>,
}

impl Config {
    pub fn from_env() -> Self {
        let jwt_secret = env::var("JWT_SECRET_KEY")
            .unwrap_or_else(|_| "VerySecretString".to_string());

        let jwt_issuer = env::var("JWT_ISSUER_KEY").ok();

        Self {
            jwt_secret,
            jwt_issuer,
        }
    }
}

