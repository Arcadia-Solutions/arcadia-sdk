use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RehashTorrentsResponse {
    pub updated_torrents_amount: i64,
}
