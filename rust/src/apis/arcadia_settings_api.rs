use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn get_arcadia_settings(
    configuration: &Configuration,
) -> Result<models::GetArcadiaSettings200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/arcadia-settings");
    super::send_json(builder).await
}

pub async fn get_public_arcadia_settings(
    configuration: &Configuration,
) -> Result<models::GetPublicArcadiaSettings200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/arcadia-settings/public");
    super::send_json(builder).await
}

pub async fn update_arcadia_settings(
    configuration: &Configuration,
    arcadia_settings: models::ArcadiaSettings,
) -> Result<models::GetArcadiaSettings200Response, Error> {
    let builder =
        super::request(configuration, Method::PUT, "/api/arcadia-settings").json(&arcadia_settings);
    super::send_json(builder).await
}
