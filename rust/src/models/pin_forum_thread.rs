use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PinForumThread {
    pub pin: bool,
    pub thread_id: i64,
}
