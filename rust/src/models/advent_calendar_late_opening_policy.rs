use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum AdventCalendarLateOpeningPolicy {
    #[default]
    #[serde(rename = "during_door_window")]
    DuringDoorWindow,
    #[serde(rename = "grace_period")]
    GracePeriod,
    #[serde(rename = "until_event_end")]
    UntilEventEnd,
}

impl std::fmt::Display for AdventCalendarLateOpeningPolicy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::DuringDoorWindow => "during_door_window",
            Self::GracePeriod => "grace_period",
            Self::UntilEventEnd => "until_event_end",
        })
    }
}
