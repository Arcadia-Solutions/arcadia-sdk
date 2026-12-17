use serde::{Deserialize, Serialize};

/// The values of an edited field before and after the edit, only documents the entries of `edits`
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FieldEdit {
    pub new: Option<serde_json::Value>,
    pub old: Option<serde_json::Value>,
}
