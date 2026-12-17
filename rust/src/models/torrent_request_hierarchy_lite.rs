use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentRequestHierarchyLite {
    pub bounty: models::TorrentRequestBounty,
    pub created_by: models::UserLite,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filled_by: Option<models::UserLite>,
    pub torrent_request: models::TorrentRequest,
    pub user_votes_amount: i32,
}
