use crate::models;
use serde::{Deserialize, Serialize};

/// The media attributes requested, depending on the media kind of the request
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TorrentRequestMedia {
    TorrentRequestMediaOneOf(Box<models::TorrentRequestMediaOneOf>),
    TorrentRequestMediaOneOf1(Box<models::TorrentRequestMediaOneOf1>),
    TorrentRequestMediaOneOf2(Box<models::TorrentRequestMediaOneOf2>),
    TorrentMediaOneOf3(Box<models::TorrentMediaOneOf3>),
    TorrentRequestMediaOneOf3(Box<models::TorrentRequestMediaOneOf3>),
}

impl Default for TorrentRequestMedia {
    fn default() -> Self {
        Self::TorrentRequestMediaOneOf(Default::default())
    }
}
