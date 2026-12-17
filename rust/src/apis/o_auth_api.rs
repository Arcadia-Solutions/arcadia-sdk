use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn o_auth_authorize(
    configuration: &Configuration,
    o_auth_authorize: models::OAuthAuthorize,
) -> Result<models::OAuthAuthorize200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/auth/oauth-authorize")
        .json(&o_auth_authorize);
    super::send_json(builder).await
}
