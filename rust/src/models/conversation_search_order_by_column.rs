use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum ConversationSearchOrderByColumn {
    #[default]
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "last_message")]
    LastMessage,
    #[serde(rename = "messages_amount")]
    MessagesAmount,
    #[serde(rename = "subject")]
    Subject,
}

impl std::fmt::Display for ConversationSearchOrderByColumn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::CreatedAt => "created_at",
            Self::LastMessage => "last_message",
            Self::MessagesAmount => "messages_amount",
            Self::Subject => "subject",
        })
    }
}
