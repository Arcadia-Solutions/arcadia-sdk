use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub earned_badges: Vec<models::UserEarnedBadgeWithDetails>,
    pub last_five_snatched_torrents: Vec<models::TitleGroupHierarchyLite>,
    pub last_five_uploaded_torrents: Vec<models::TitleGroupHierarchyLite>,
    pub torrent_clients: Vec<models::TorrentClient>,
    pub user: models::User,
    pub user_warnings: Vec<models::UserWarning>,
}
