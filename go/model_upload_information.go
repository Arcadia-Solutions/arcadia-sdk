package arcadia

type UploadInformation struct {
	AllowUploaderSetTorrentBonusPointsCost bool   `json:"allow_uploader_set_torrent_bonus_points_cost"`
	AnnounceUrl                            string `json:"announce_url"`
	BonusPointsGivenOnUpload               int64  `json:"bonus_points_given_on_upload"`
	DefaultTorrentBonusPointsCost          int64  `json:"default_torrent_bonus_points_cost"`
	// External sources available on this instance, built in ones and the ones provided by plugins.
	ExternalSources   []ExternalSource `json:"external_sources"`
	UploadPageTopText *string          `json:"upload_page_top_text,omitempty"`
}
