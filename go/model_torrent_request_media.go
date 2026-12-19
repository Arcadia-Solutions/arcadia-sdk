package arcadia

// TorrentRequestMedia The media attributes requested, depending on the media kind of the request
type TorrentRequestMedia struct {
	AudioBitrateSampling  []AudioBitrateSampling       `json:"audio_bitrate_sampling,omitempty"`
	AudioChannels         []AudioChannels              `json:"audio_channels,omitempty"`
	AudioCodec            []AudioCodec                 `json:"audio_codec,omitempty"`
	Languages             []Language                   `json:"languages,omitempty"`
	MediaKind             TorrentRequestMediaMediaKind `json:"media_kind"`
	SubtitleLanguages     []Language                   `json:"subtitle_languages,omitempty"`
	VideoCodec            []VideoCodec                 `json:"video_codec,omitempty"`
	VideoResolution       []VideoResolution            `json:"video_resolution,omitempty"`
	VideoResolutionOtherX *int32                       `json:"video_resolution_other_x,omitempty"`
	VideoResolutionOtherY *int32                       `json:"video_resolution_other_y,omitempty"`
	MinimumLogScore       *int32                       `json:"minimum_log_score,omitempty"`
}

type TorrentRequestMediaMediaKind string

const (
	TorrentRequestMediaMediaKindVideo       TorrentRequestMediaMediaKind = "video"
	TorrentRequestMediaMediaKindMusic       TorrentRequestMediaMediaKind = "music"
	TorrentRequestMediaMediaKindSpokenAudio TorrentRequestMediaMediaKind = "spoken_audio"
	TorrentRequestMediaMediaKindEbook       TorrentRequestMediaMediaKind = "ebook"
	TorrentRequestMediaMediaKindSoftware    TorrentRequestMediaMediaKind = "software"
)
