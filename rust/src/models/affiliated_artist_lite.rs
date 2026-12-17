use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AffiliatedArtistLite {
    pub artist_id: i64,
    pub name: String,
}
