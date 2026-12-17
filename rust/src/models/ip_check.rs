use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct IpCheck {
    /// Name of the provider in the configuration.
    pub provider: String,
    pub result: models::IpCheckResult,
}
