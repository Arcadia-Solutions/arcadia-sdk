use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum DonationOrderBy {
    #[default]
    #[serde(rename = "donated_at")]
    DonatedAt,
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "amount")]
    Amount,
}

impl std::fmt::Display for DonationOrderBy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::DonatedAt => "donated_at",
            Self::CreatedAt => "created_at",
            Self::Amount => "amount",
        })
    }
}
