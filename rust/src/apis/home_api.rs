use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn get_home_data(
    configuration: &Configuration,
) -> Result<models::GetHomeData200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/home");
    super::send_json(builder).await
}
