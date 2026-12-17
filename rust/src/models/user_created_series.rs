use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedSeries {
    pub banners: Vec<String>,
    pub covers: Vec<String>,
    pub description: String,
    pub name: String,
    pub tags: Vec<String>,
}
