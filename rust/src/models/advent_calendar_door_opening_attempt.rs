use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdventCalendarDoorOpeningAttempt {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub passphrase: Option<String>,
}
