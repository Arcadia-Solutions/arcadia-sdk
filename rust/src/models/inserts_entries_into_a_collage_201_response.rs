use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct InsertsEntriesIntoACollage201Response {
    pub data: Vec<models::TitleGroupCollage>,
    pub side_effects: Vec<models::SideEffect>,
}
