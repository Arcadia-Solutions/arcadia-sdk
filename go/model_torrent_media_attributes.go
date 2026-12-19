package arcadia

// TorrentMediaAttributes The columns of the media attributes, as sent by the client
type TorrentMediaAttributes struct {
	// in kb/s
	AudioBitrate         *int32                `json:"audio_bitrate,omitempty"`
	AudioBitrateSampling *AudioBitrateSampling `json:"audio_bitrate_sampling,omitempty"`
	AudioChannels        *AudioChannels        `json:"audio_channels,omitempty"`
	AudioCodec           *AudioCodec           `json:"audio_codec,omitempty"`
	// in seconds
	Duration              *int32           `json:"duration,omitempty"`
	Languages             []Language       `json:"languages"`
	SubtitleLanguages     []Language       `json:"subtitle_languages"`
	Version               *string          `json:"version,omitempty"`
	VideoCodec            *VideoCodec      `json:"video_codec,omitempty"`
	VideoResolution       *VideoResolution `json:"video_resolution,omitempty"`
	VideoResolutionOtherX *int32           `json:"video_resolution_other_x,omitempty"`
	VideoResolutionOtherY *int32           `json:"video_resolution_other_y,omitempty"`
}
