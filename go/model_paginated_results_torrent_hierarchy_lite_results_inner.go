package arcadia

import "time"

type PaginatedResultsTorrentHierarchyLiteResultsInner struct {
	BonusPointsSnatchCost int64           `json:"bonus_points_snatch_cost"`
	Container             string          `json:"container"`
	CreatedAt             time.Time       `json:"created_at"`
	CreatedBy             *UserLite       `json:"created_by,omitempty"`
	DownloadFactor        int32           `json:"download_factor"`
	EditionGroupId        int32           `json:"edition_group_id"`
	ExtraText             *string         `json:"extra_text,omitempty"`
	Extras                []Extras        `json:"extras"`
	Features              []Features      `json:"features"`
	Grabbed               int64           `json:"grabbed"`
	Id                    int32           `json:"id"`
	Leechers              int64           `json:"leechers"`
	LogChecksum           *LogChecksum    `json:"log_checksum,omitempty"`
	LogScore              *int32          `json:"log_score,omitempty"`
	Media                 TorrentMedia    `json:"media"`
	PeerStatus            *PeerStatus     `json:"peer_status,omitempty"`
	ReleaseGroup          *string         `json:"release_group,omitempty"`
	ReleaseName           *string         `json:"release_name,omitempty"`
	Reports               []TorrentReport `json:"reports"`
	Seeders               int64           `json:"seeders"`
	Size                  int64           `json:"size"`
	StaffChecked          bool            `json:"staff_checked"`
	TimesCompleted        int32           `json:"times_completed"`
	Trumpable             *string         `json:"trumpable,omitempty"`
	UploadFactor          int32           `json:"upload_factor"`
	UploadMethod          string          `json:"upload_method"`
	// `created_by` is only filled for the uploader themselves and for the users allowed to see the information hidden by the paranoia settings, this tells them the upload is anonymous.
	UploadedAsAnonymous bool `json:"uploaded_as_anonymous"`
}
