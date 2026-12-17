use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedTorrentRequestVote {
    pub bounty_bonus_points: i64,
    pub bounty_upload: i64,
    pub torrent_request_id: i64,
}
