use super::{Error, configuration::Configuration};
use crate::models;
use reqwest::Method;

pub async fn create_invitation(
    configuration: &Configuration,
    sent_invitation: models::SentInvitation,
) -> Result<models::CreateInvitation200Response, Error> {
    let builder =
        super::request(configuration, Method::POST, "/api/invitations").json(&sent_invitation);
    super::send_json(builder).await
}

pub async fn search_sent_invitations(
    configuration: &Configuration,
    inviter_notes: &str,
    page: i32,
    page_size: i32,
    order_by_column: models::InvitationSearchOrderByColumn,
    order_by_direction: models::OrderByDirection,
    show_foreign_invitations: bool,
    receiver_username: Option<&str>,
) -> Result<models::SearchSentInvitations200Response, Error> {
    let builder = super::request(configuration, Method::GET, "/api/invitations")
        .query(&[("receiver_username", receiver_username)])
        .query(&[("inviter_notes", inviter_notes)])
        .query(&[("page", page)])
        .query(&[("page_size", page_size)])
        .query(&[("order_by_column", order_by_column)])
        .query(&[("order_by_direction", order_by_direction)])
        .query(&[("show_foreign_invitations", show_foreign_invitations)]);
    super::send_json(builder).await
}
