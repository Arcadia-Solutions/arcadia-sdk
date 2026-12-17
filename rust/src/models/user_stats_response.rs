use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserStatsResponse {
    /// users repartition per country, from their registration ip
    pub countries: Vec<models::CountryStatsDataPoint>,
    /// registrations per period
    pub data: Vec<models::UserStatsDataPoint>,
    /// users that registered during the period
    pub new_users: i64,
    /// torrent clients repartition
    pub torrent_clients: Vec<models::TorrentClientStatsDataPoint>,
}
