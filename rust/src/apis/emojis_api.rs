use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_emoji(
    configuration: &Configuration,
    name: &str,
    image: Option<reqwest::multipart::Part>,
    unicode_character: Option<&str>,
) -> Result<models::EditEmoji200Response, Error> {
    let mut form = reqwest::multipart::Form::new();
    if let Some(value) = image {
        form = form.part("image", value);
    }
    form = form.text("name", name.to_string());
    if let Some(value) = unicode_character {
        form = form.text("unicode_character", value.to_string());
    }
    let builder = super::request(configuration, Method::POST, "/api/emojis").multipart(form);
    super::send_json(builder).await
}

pub async fn delete_emoji(configuration: &Configuration, id: i32) -> Result<(), Error> {
    let builder = super::request(configuration, Method::DELETE, "/api/emojis").query(&[("id", id)]);
    super::send(builder).await.map(drop)
}

pub async fn edit_emoji(
    configuration: &Configuration,
    id: i32,
    name: &str,
    image: Option<reqwest::multipart::Part>,
    unicode_character: Option<&str>,
) -> Result<models::EditEmoji200Response, Error> {
    let mut form = reqwest::multipart::Form::new();
    form = form.text("id", id.to_string());
    if let Some(value) = image {
        form = form.part("image", value);
    }
    form = form.text("name", name.to_string());
    if let Some(value) = unicode_character {
        form = form.text("unicode_character", value.to_string());
    }
    let builder = super::request(configuration, Method::PUT, "/api/emojis").multipart(form);
    super::send_json(builder).await
}

pub async fn get_emoji_image(
    configuration: &Configuration,
    emoji_id: i32,
) -> Result<reqwest::Response, Error> {
    let builder = super::request(
        configuration,
        Method::GET,
        &format!("/api/emojis/{emoji_id}/image", emoji_id = emoji_id),
    );
    super::send(builder).await
}

pub async fn get_emojis(
    configuration: &Configuration,
) -> Result<models::GetEmojis200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/emojis");
    super::send_json(builder).await
}

pub async fn get_emojis_usage(
    configuration: &Configuration,
) -> Result<models::GetEmojisUsage200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/emojis/usage");
    super::send_json(builder).await
}

pub async fn reorder_emojis(
    configuration: &Configuration,
    reorder_emojis: models::ReorderEmojis,
) -> Result<(), Error> {
    let builder =
        super::request(configuration, Method::PUT, "/api/emojis/reorder").json(&reorder_emojis);
    super::send(builder).await.map(drop)
}

pub async fn set_emoji_enabled(
    configuration: &Configuration,
    emoji_enabled_update: models::EmojiEnabledUpdate,
) -> Result<(), Error> {
    let builder = super::request(configuration, Method::PUT, "/api/emojis/enabled")
        .json(&emoji_enabled_update);
    super::send(builder).await.map(drop)
}
