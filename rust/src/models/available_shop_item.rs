use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum AvailableShopItem {
    #[default]
    #[serde(rename = "upload_amount")]
    UploadAmount,
    #[serde(rename = "freeleech_tokens")]
    FreeleechTokens,
    #[serde(rename = "user_class_promotion")]
    UserClassPromotion,
}

impl std::fmt::Display for AvailableShopItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::UploadAmount => "upload_amount",
            Self::FreeleechTokens => "freeleech_tokens",
            Self::UserClassPromotion => "user_class_promotion",
        })
    }
}
