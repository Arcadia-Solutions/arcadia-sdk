use serde::{Deserialize, Serialize};

/// A rating returned by an external source plugin along with the title.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ScrapedPublicRating {
    /// one of the title group's `external_links`, as cleaned by the plugin
    pub external_link: String,
    pub rating: f64,
    pub votes: i64,
}
