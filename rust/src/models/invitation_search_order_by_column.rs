use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum InvitationSearchOrderByColumn {
    #[default]
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "receiver_username")]
    ReceiverUsername,
    #[serde(rename = "receiver_email")]
    ReceiverEmail,
    #[serde(rename = "inviter_username")]
    InviterUsername,
    #[serde(rename = "inviter_notes")]
    InviterNotes,
    #[serde(rename = "expires_at")]
    ExpiresAt,
}

impl std::fmt::Display for InvitationSearchOrderByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::CreatedAt => "created_at",
            Self::ReceiverUsername => "receiver_username",
            Self::ReceiverEmail => "receiver_email",
            Self::InviterUsername => "inviter_username",
            Self::InviterNotes => "inviter_notes",
            Self::ExpiresAt => "expires_at",
        })
    }
}
