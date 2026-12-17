use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct EditedSeries {
    pub banners: Vec<String>,
    pub covers: Vec<String>,
    pub description: String,
    pub id: i64,
    pub name: String,
    pub tags: Vec<String>,
}
