use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, Default, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize,
)]
pub enum TorrentStatsGroupBy {
    #[default]
    #[serde(rename = "none")]
    None,
    #[serde(rename = "video_resolution")]
    VideoResolution,
    #[serde(rename = "video_codec")]
    VideoCodec,
    #[serde(rename = "audio_codec")]
    AudioCodec,
    #[serde(rename = "audio_channels")]
    AudioChannels,
    #[serde(rename = "audio_bitrate_sampling")]
    AudioBitrateSampling,
    #[serde(rename = "container")]
    Container,
    #[serde(rename = "source")]
    Source,
    #[serde(rename = "upload_method")]
    UploadMethod,
    #[serde(rename = "content_type")]
    ContentType,
    #[serde(rename = "category")]
    Category,
    #[serde(rename = "platform")]
    Platform,
    #[serde(rename = "original_language")]
    OriginalLanguage,
    #[serde(rename = "country_from")]
    CountryFrom,
}

impl std::fmt::Display for TorrentStatsGroupBy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::None => "none",
            Self::VideoResolution => "video_resolution",
            Self::VideoCodec => "video_codec",
            Self::AudioCodec => "audio_codec",
            Self::AudioChannels => "audio_channels",
            Self::AudioBitrateSampling => "audio_bitrate_sampling",
            Self::Container => "container",
            Self::Source => "source",
            Self::UploadMethod => "upload_method",
            Self::ContentType => "content_type",
            Self::Category => "category",
            Self::Platform => "platform",
            Self::OriginalLanguage => "original_language",
            Self::CountryFrom => "country_from",
        })
    }
}
