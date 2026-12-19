package arcadia

type UserCreatedTorrentRequest struct {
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
	// required for books and cleared for the other content types, it decides if the request is for an ebook or an audiobook
	BookFormat   *BookFormat                   `json:"book_format,omitempty"`
	Container    []string                      `json:"container"`
	Description  *string                       `json:"description,omitempty"`
	EditionName  *string                       `json:"edition_name,omitempty"`
	Features     []Features                    `json:"features"`
	InitialVote  UserCreatedTorrentRequestVote `json:"initial_vote"`
	ReleaseGroup *string                       `json:"release_group,omitempty"`
	Source       []Source                      `json:"source"`
	TitleGroupId int32                         `json:"title_group_id"`
}
