use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CssSheetsEnriched {
    pub css_sheets: Vec<models::CssSheet>,
    pub default_sheet_name: String,
}
