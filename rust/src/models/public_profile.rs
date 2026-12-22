use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PublicProfile {
    pub earned_badges: Vec<models::UserEarnedBadgeWithDetails>,
    /// the confirmed ones, only sent to the user themselves and to the users who can see foreign hit and runs, not set when the hit and runs are disabled
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hit_and_runs: Option<i64>,
    /// only sent to the users who can see foreign invitations
    #[serde(skip_serializing_if = "Option::is_none")]
    pub invite_info: Option<models::InviteInfo>,
    pub last_five_snatched_torrents: Vec<models::TitleGroupHierarchyLite>,
    pub last_five_uploaded_torrents: Vec<models::TitleGroupHierarchyLite>,
    pub torrent_clients: Vec<models::TorrentClient>,
    pub user: models::PublicUser,
}
