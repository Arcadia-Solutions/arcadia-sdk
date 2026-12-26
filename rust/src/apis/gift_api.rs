use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_gift(
    configuration: &Configuration,
    user_created_gift: models::UserCreatedGift,
) -> Result<models::CreateGift200Response, Error> {
    let builder =
        super::request(configuration, Method::POST, "/api/gifts").json(&user_created_gift);
    super::send_json(builder).await
}

pub async fn create_mass_gift(
    configuration: &Configuration,
    mass_gift_request: models::MassGiftRequest,
) -> Result<models::CreateMassGift201Response, Error> {
    let builder =
        super::request(configuration, Method::POST, "/api/gifts/mass").json(&mass_gift_request);
    super::send_json(builder).await
}
