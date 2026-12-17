use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RemoveAffiliatedArtistsForm {
    pub affiliation_ids: Vec<i64>,
}
