use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn buy_freeleech_tokens(
    configuration: &Configuration,
    buy_freeleech_tokens_request: models::BuyFreeleechTokensRequest,
) -> Result<(), Error> {
    let builder = super::request(
        configuration,
        Method::POST,
        "/api/shop/buy-freeleech-tokens",
    )
    .json(&buy_freeleech_tokens_request);
    super::send(builder).await.map(drop)
}

pub async fn buy_promotion(configuration: &Configuration) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/shop/buy-promotion");
    super::send(builder).await.map(drop)
}

pub async fn buy_upload(
    configuration: &Configuration,
    buy_upload_request: models::BuyUploadRequest,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::POST, "/api/shop/buy-upload")
        .json(&buy_upload_request);
    super::send(builder).await.map(drop)
}

pub async fn get_shop_pricing(
    configuration: &Configuration,
) -> Result<models::GetShopPricing200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/shop/pricing");
    super::send_json(builder).await
}
