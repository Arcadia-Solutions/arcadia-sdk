use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum AdventCalendarDoorOpenerOrderByColumn {
    #[default]
    #[serde(rename = "opened_at")]
    OpenedAt,
    #[serde(rename = "username")]
    Username,
    #[serde(rename = "upload")]
    Upload,
    #[serde(rename = "download_removed")]
    DownloadRemoved,
    #[serde(rename = "freeleech_tokens")]
    FreeleechTokens,
    #[serde(rename = "invitations")]
    Invitations,
    #[serde(rename = "bonus_points")]
    BonusPoints,
}

impl std::fmt::Display for AdventCalendarDoorOpenerOrderByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::OpenedAt => "opened_at",
            Self::Username => "username",
            Self::Upload => "upload",
            Self::DownloadRemoved => "download_removed",
            Self::FreeleechTokens => "freeleech_tokens",
            Self::Invitations => "invitations",
            Self::BonusPoints => "bonus_points",
        })
    }
}
