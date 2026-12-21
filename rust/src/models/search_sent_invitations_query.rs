use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchSentInvitationsQuery {
    pub inviter_notes: String,
    pub order_by_column: models::InvitationSearchOrderByColumn,
    pub order_by_direction: models::OrderByDirection,
    pub page: i32,
    pub page_size: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub receiver_username: Option<String>,
    pub show_foreign_invitations: bool,
}
