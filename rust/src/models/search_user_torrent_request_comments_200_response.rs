use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchUserTorrentRequestComments200Response {
    pub data: models::PaginatedResultsTorrentRequestCommentWithLocation,
    pub side_effects: Vec<models::SideEffect>,
}
