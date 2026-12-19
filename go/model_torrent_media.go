package arcadia

// TorrentMedia The media attributes of a torrent, depending on its media kind
type TorrentMedia struct {
	AudioBitrate          *int32                `json:"audio_bitrate,omitempty"`
	AudioBitrateSampling  *AudioBitrateSampling `json:"audio_bitrate_sampling,omitempty"`
	AudioChannels         *AudioChannels        `json:"audio_channels,omitempty"`
	AudioCodec            *AudioCodec           `json:"audio_codec,omitempty"`
	Duration              *int32                `json:"duration,omitempty"`
	Languages             []Language            `json:"languages,omitempty"`
	MediaKind             TorrentMediaMediaKind `json:"media_kind"`
	SubtitleLanguages     []Language            `json:"subtitle_languages,omitempty"`
	VideoCodec            *VideoCodec           `json:"video_codec,omitempty"`
	VideoResolution       *VideoResolution      `json:"video_resolution,omitempty"`
	VideoResolutionOtherX *int32                `json:"video_resolution_other_x,omitempty"`
	VideoResolutionOtherY *int32                `json:"video_resolution_other_y,omitempty"`
	Version               *string               `json:"version,omitempty"`
}

type TorrentMediaMediaKind string

const (
	TorrentMediaMediaKindVideo       TorrentMediaMediaKind = "video"
	TorrentMediaMediaKindMusic       TorrentMediaMediaKind = "music"
	TorrentMediaMediaKindSpokenAudio TorrentMediaMediaKind = "spoken_audio"
	TorrentMediaMediaKindEbook       TorrentMediaMediaKind = "ebook"
	TorrentMediaMediaKindSoftware    TorrentMediaMediaKind = "software"
)
