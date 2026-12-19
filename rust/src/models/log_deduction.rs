use serde::{Deserialize, Serialize};

/// A deduction of a rip log score, `points` being the amount removed
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LogDeduction {
    pub points: i32,
    pub reason: String,
}
