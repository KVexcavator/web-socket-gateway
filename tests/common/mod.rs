use ws_gateway::config::Config;

pub fn test_config() -> Config {
    Config {
        jwt_secret: "test".into(),
        jwt_issuer: None,
    }
}