use serde::{Deserialize, Serialize};

/// How the users of a search are matched against the searched permissions.
#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum UserPermissionMatchMode {
    #[default]
    #[serde(rename = "any")]
    Any,
    #[serde(rename = "all")]
    All,
}

impl std::fmt::Display for UserPermissionMatchMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Any => "any",
            Self::All => "all",
        })
    }
}
