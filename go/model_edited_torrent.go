package arcadia

type EditedTorrent struct {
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
	BonusPointsSnatchCost int64            `json:"bonus_points_snatch_cost"`
	Container             string           `json:"container"`
	Description           *string          `json:"description,omitempty"`
	EditionGroupId        int32            `json:"edition_group_id"`
	ExtraText             *string          `json:"extra_text,omitempty"`
	Extras                []Extras         `json:"extras"`
	Features              []Features       `json:"features"`
	Id                    int32            `json:"id"`
	Logs                  []string         `json:"logs"`
	Mediainfo             *string          `json:"mediainfo,omitempty"`
	ReleaseGroup          *string          `json:"release_group,omitempty"`
	ReleaseName           *string          `json:"release_name,omitempty"`
	Trumpable             *string          `json:"trumpable,omitempty"`
	UploadedAsAnonymous   bool             `json:"uploaded_as_anonymous"`
}
