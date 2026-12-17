use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CountryStatsDataPoint {
    pub count: i64,
    /// ISO 3166-1 alpha-2
    pub country_code: String,
}
