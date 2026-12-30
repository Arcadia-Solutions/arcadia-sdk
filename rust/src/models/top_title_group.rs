use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TopTitleGroup {
    /// in the period of the top
    pub snatches: i64,
    /// without its edition groups
    pub title_group: models::TitleGroupHierarchyLite,
}
