use serde::{Deserialize, Serialize};

/// `name` is the name or title of the subscribed item
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum SubscriptionOrderByColumn {
    #[default]
    #[serde(rename = "name")]
    Name,
    #[serde(rename = "subscribed_at")]
    SubscribedAt,
}

impl std::fmt::Display for SubscriptionOrderByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Name => "name",
            Self::SubscribedAt => "subscribed_at",
        })
    }
}
