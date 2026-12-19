package arcadia

// TorrentRequestMediaAttributes The columns of the media attributes, as sent by the client
type TorrentRequestMediaAttributes struct {
	AudioBitrateSampling []AudioBitrateSampling `json:"audio_bitrate_sampling"`
	AudioChannels        []AudioChannels        `json:"audio_channels"`
	AudioCodec           []AudioCodec           `json:"audio_codec"`
	Languages            []Language             `json:"languages"`
	// lowest score a rip log of the torrent must have (0 to 100), no log is required when missing
	MinimumLogScore       *int32            `json:"minimum_log_score,omitempty"`
	SubtitleLanguages     []Language        `json:"subtitle_languages"`
	VideoCodec            []VideoCodec      `json:"video_codec"`
	VideoResolution       []VideoResolution `json:"video_resolution"`
	VideoResolutionOtherX *int32            `json:"video_resolution_other_x,omitempty"`
	VideoResolutionOtherY *int32            `json:"video_resolution_other_y,omitempty"`
}
