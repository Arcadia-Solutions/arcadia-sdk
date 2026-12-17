use crate::models;
use serde::{Deserialize, Serialize};

/// The media attributes of a torrent, depending on its media kind
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TorrentMedia {
    TorrentMediaOneOf(Box<models::TorrentMediaOneOf>),
    TorrentMediaOneOf1(Box<models::TorrentMediaOneOf1>),
    TorrentMediaOneOf2(Box<models::TorrentMediaOneOf2>),
    TorrentMediaOneOf3(Box<models::TorrentMediaOneOf3>),
    TorrentMediaOneOf4(Box<models::TorrentMediaOneOf4>),
}

impl Default for TorrentMedia {
    fn default() -> Self {
        Self::TorrentMediaOneOf(Default::default())
    }
}
