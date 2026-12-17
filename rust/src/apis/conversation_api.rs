use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_conversation(
    configuration: &Configuration,
    user_created_conversation: models::UserCreatedConversation,
) -> Result<models::CreateConversation200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/conversations")
        .json(&user_created_conversation);
    super::send_json(builder).await
}

pub async fn create_conversation_message(
    configuration: &Configuration,
    user_created_conversation_message: models::UserCreatedConversationMessage,
) -> Result<models::CreateConversationMessage200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/conversations/messages")
        .json(&user_created_conversation_message);
    super::send_json(builder).await
}

pub async fn create_mass_conversation(
    configuration: &Configuration,
    mass_message_request: models::MassMessageRequest,
) -> Result<models::CreateMassConversation200Response, Error> {
    let builder = super::request(configuration, Method::POST, "/api/conversations/mass")
        .json(&mass_message_request);
    super::send_json(builder).await
}

pub async fn get_conversation(
    configuration: &Configuration,
    id: i64,
) -> Result<models::GetConversation200Response, Error> {
    let builder =
        super::request(configuration, Method::GET, "/api/conversations").query(&[("id", id)]);
    super::send_json(builder).await
}
