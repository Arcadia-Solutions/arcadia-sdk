use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MoveTorrentToEditionGroup {
    pub target_edition_group_id: i32,
    pub torrent_id: i32,
}
