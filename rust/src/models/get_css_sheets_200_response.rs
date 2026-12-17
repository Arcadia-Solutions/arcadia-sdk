use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GetCssSheets200Response {
    pub data: models::CssSheetsEnriched,
    pub side_effects: Vec<models::SideEffect>,
}
