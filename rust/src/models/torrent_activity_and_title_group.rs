use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TorrentActivityAndTitleGroup {
    pub title_group: models::TitleGroupHierarchyLite,
    pub torrent_activity: models::TorrentActivity,
}
