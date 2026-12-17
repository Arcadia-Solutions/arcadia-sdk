use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MarkTorrentDeletionsAsReadForm {
    pub torrent_ids: Vec<i32>,
}
