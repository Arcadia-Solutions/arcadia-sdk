use crate::models;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct UserCreatedTorrentRequest {
    pub audio_bitrate_sampling: Vec<models::AudioBitrateSampling>,
    pub audio_channels: Vec<models::AudioChannels>,
    pub audio_codec: Vec<models::AudioCodec>,
    pub languages: Vec<models::Language>,
    /// lowest score a rip log of the torrent must have (0 to 100), no log is required when missing
    #[serde(skip_serializing_if = "Option::is_none")]
    pub minimum_log_score: Option<i32>,
    pub subtitle_languages: Vec<models::Language>,
    pub video_codec: Vec<models::VideoCodec>,
    pub video_resolution: Vec<models::VideoResolution>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_resolution_other_x: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video_resolution_other_y: Option<i32>,
    /// required for books and cleared for the other content types, it decides if the request is for an ebook or an audiobook
    #[serde(skip_serializing_if = "Option::is_none")]
    pub book_format: Option<models::BookFormat>,
    pub container: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edition_name: Option<String>,
    pub features: Vec<models::Features>,
    pub initial_vote: models::UserCreatedTorrentRequestVote,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_group: Option<String>,
    pub source: Vec<models::Source>,
    pub title_group_id: i32,
}
