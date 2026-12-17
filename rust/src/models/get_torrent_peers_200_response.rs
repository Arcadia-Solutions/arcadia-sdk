use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetTorrentPeers200Response {
    pub data: Vec<models::PublicPeer>,
    pub side_effects: Vec<models::SideEffect>,
}
