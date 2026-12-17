use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum Language {
    #[default]
    #[serde(rename = "Albanian")]
    Albanian,
    #[serde(rename = "Arabic")]
    Arabic,
    #[serde(rename = "Belarusian")]
    Belarusian,
    #[serde(rename = "Bengali")]
    Bengali,
    #[serde(rename = "Bosnian")]
    Bosnian,
    #[serde(rename = "Bulgarian")]
    Bulgarian,
    #[serde(rename = "Cantonese")]
    Cantonese,
    #[serde(rename = "Catalan")]
    Catalan,
    #[serde(rename = "Chinese")]
    Chinese,
    #[serde(rename = "Chinese Simplified")]
    ChineseSimplified,
    #[serde(rename = "Chinese Traditional")]
    ChineseTraditional,
    #[serde(rename = "Croatian")]
    Croatian,
    #[serde(rename = "Czech")]
    Czech,
    #[serde(rename = "Danish")]
    Danish,
    #[serde(rename = "Dutch")]
    Dutch,
    #[serde(rename = "English")]
    English,
    #[serde(rename = "Estonian")]
    Estonian,
    #[serde(rename = "Finnish")]
    Finnish,
    #[serde(rename = "French")]
    French,
    #[serde(rename = "German")]
    German,
    #[serde(rename = "Greek")]
    Greek,
    #[serde(rename = "Hebrew")]
    Hebrew,
    #[serde(rename = "Hindi")]
    Hindi,
    #[serde(rename = "Hungarian")]
    Hungarian,
    #[serde(rename = "Icelandic")]
    Icelandic,
    #[serde(rename = "Indonesian")]
    Indonesian,
    #[serde(rename = "Italian")]
    Italian,
    #[serde(rename = "Japanese")]
    Japanese,
    #[serde(rename = "Kannada")]
    Kannada,
    #[serde(rename = "Korean")]
    Korean,
    #[serde(rename = "Latvian")]
    Latvian,
    #[serde(rename = "Lithuanian")]
    Lithuanian,
    #[serde(rename = "Macedonian")]
    Macedonian,
    #[serde(rename = "Malay")]
    Malay,
    #[serde(rename = "Malayalam")]
    Malayalam,
    #[serde(rename = "Mandarin")]
    Mandarin,
    #[serde(rename = "Nepali")]
    Nepali,
    #[serde(rename = "Norwegian")]
    Norwegian,
    #[serde(rename = "Persian")]
    Persian,
    #[serde(rename = "Polish")]
    Polish,
    #[serde(rename = "Portuguese")]
    Portuguese,
    #[serde(rename = "Romanian")]
    Romanian,
    #[serde(rename = "Russian")]
    Russian,
    #[serde(rename = "Serbian")]
    Serbian,
    #[serde(rename = "Slovak")]
    Slovak,
    #[serde(rename = "Slovenian")]
    Slovenian,
    #[serde(rename = "Spanish")]
    Spanish,
    #[serde(rename = "Swedish")]
    Swedish,
    #[serde(rename = "Tamil")]
    Tamil,
    #[serde(rename = "Tagalog")]
    Tagalog,
    #[serde(rename = "Telugu")]
    Telugu,
    #[serde(rename = "Thai")]
    Thai,
    #[serde(rename = "Turkish")]
    Turkish,
    #[serde(rename = "Ukrainian")]
    Ukrainian,
    #[serde(rename = "Vietnamese")]
    Vietnamese,
    #[serde(rename = "Wolof")]
    Wolof,
    #[serde(rename = "Other")]
    Other,
}

impl std::fmt::Display for Language {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Albanian => "Albanian",
            Self::Arabic => "Arabic",
            Self::Belarusian => "Belarusian",
            Self::Bengali => "Bengali",
            Self::Bosnian => "Bosnian",
            Self::Bulgarian => "Bulgarian",
            Self::Cantonese => "Cantonese",
            Self::Catalan => "Catalan",
            Self::Chinese => "Chinese",
            Self::ChineseSimplified => "Chinese Simplified",
            Self::ChineseTraditional => "Chinese Traditional",
            Self::Croatian => "Croatian",
            Self::Czech => "Czech",
            Self::Danish => "Danish",
            Self::Dutch => "Dutch",
            Self::English => "English",
            Self::Estonian => "Estonian",
            Self::Finnish => "Finnish",
            Self::French => "French",
            Self::German => "German",
            Self::Greek => "Greek",
            Self::Hebrew => "Hebrew",
            Self::Hindi => "Hindi",
            Self::Hungarian => "Hungarian",
            Self::Icelandic => "Icelandic",
            Self::Indonesian => "Indonesian",
            Self::Italian => "Italian",
            Self::Japanese => "Japanese",
            Self::Kannada => "Kannada",
            Self::Korean => "Korean",
            Self::Latvian => "Latvian",
            Self::Lithuanian => "Lithuanian",
            Self::Macedonian => "Macedonian",
            Self::Malay => "Malay",
            Self::Malayalam => "Malayalam",
            Self::Mandarin => "Mandarin",
            Self::Nepali => "Nepali",
            Self::Norwegian => "Norwegian",
            Self::Persian => "Persian",
            Self::Polish => "Polish",
            Self::Portuguese => "Portuguese",
            Self::Romanian => "Romanian",
            Self::Russian => "Russian",
            Self::Serbian => "Serbian",
            Self::Slovak => "Slovak",
            Self::Slovenian => "Slovenian",
            Self::Spanish => "Spanish",
            Self::Swedish => "Swedish",
            Self::Tamil => "Tamil",
            Self::Tagalog => "Tagalog",
            Self::Telugu => "Telugu",
            Self::Thai => "Thai",
            Self::Turkish => "Turkish",
            Self::Ukrainian => "Ukrainian",
            Self::Vietnamese => "Vietnamese",
            Self::Wolof => "Wolof",
            Self::Other => "Other",
        })
    }
}
