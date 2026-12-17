use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn upload_image(
    configuration: &Configuration,
    image: reqwest::multipart::Part,
) -> Result<models::UploadImage200Response, Error> {
    let mut form = reqwest::multipart::Form::new();
    form = form.part("image", image);
    let builder =
        super::request(configuration, Method::POST, "/api/image-host/upload").multipart(form);
    super::send_json(builder).await
}
