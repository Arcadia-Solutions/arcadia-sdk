use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Artist {
    pub aliases: Vec<String>,
    pub created_at: chrono::DateTime<chrono::FixedOffset>,
    pub created_by_id: i32,
    pub description: String,
    pub edition_groups_amount: i32,
    pub external_links: Vec<String>,
    pub id: i64,
    pub leechers_amount: i32,
    pub name: String,
    pub pictures: Vec<String>,
    pub seeders_amount: i32,
    pub snatches_amount: i32,
    pub title_groups_amount: i32,
    pub torrents_amount: i32,
    pub total_size: i64,
}
