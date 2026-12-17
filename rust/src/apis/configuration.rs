#[derive(Clone)]
pub struct Configuration {
    pub base_path: String,
    pub user_agent: Option<String>,
    pub client: reqwest::Client,
    pub bearer_access_token: Option<String>,
}

impl std::fmt::Debug for Configuration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Configuration")
            .field("base_path", &self.base_path)
            .field("user_agent", &self.user_agent)
            .field("client", &self.client)
            .field(
                "bearer_access_token",
                &self.bearer_access_token.as_ref().map(|_| "[REDACTED]"),
            )
            .finish()
    }
}

impl Default for Configuration {
    fn default() -> Self {
        Configuration {
            base_path: String::new(),
            user_agent: Some(concat!("arcadia-api-client/", env!("CARGO_PKG_VERSION")).to_owned()),
            client: reqwest::Client::new(),
            bearer_access_token: None,
        }
    }
}
