use serde::{Deserialize, Serialize};

/// The periods end now, `last_day` is the last 24 hours
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum TopPeriod {
    #[default]
    #[serde(rename = "last_day")]
    LastDay,
    #[serde(rename = "last_week")]
    LastWeek,
    #[serde(rename = "last_month")]
    LastMonth,
    #[serde(rename = "last_year")]
    LastYear,
    #[serde(rename = "all_time")]
    AllTime,
}

impl std::fmt::Display for TopPeriod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::LastDay => "last_day",
            Self::LastWeek => "last_week",
            Self::LastMonth => "last_month",
            Self::LastYear => "last_year",
            Self::AllTime => "all_time",
        })
    }
}
