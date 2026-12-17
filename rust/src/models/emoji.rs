use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Emoji {
    /// Disabled emojis are hidden from the reaction picker, but existing reactions using them are still returned and counted.
    pub enabled: bool,
    pub id: i32,
    /// Seconds since the unix epoch of the last edit, used to build a cache busting image URL.
    pub image_version: i64,
    pub name: String,
    pub sort_order: i32,
    /// Set when the emoji is a unicode character, null when it is a stored image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unicode_character: Option<String>,
}
