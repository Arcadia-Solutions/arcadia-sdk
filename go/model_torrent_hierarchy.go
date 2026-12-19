package arcadia

import "time"

type TorrentHierarchy struct {
	BonusPointsSnatchCost int64            `json:"bonus_points_snatch_cost"`
	Container             string           `json:"container"`
	CreatedAt             time.Time        `json:"created_at"`
	CreatedBy             *UserLite        `json:"created_by,omitempty"`
	CreatedById           *int32           `json:"created_by_id,omitempty"`
	Description           *string          `json:"description,omitempty"`
	DownloadFactor        int32            `json:"download_factor"`
	EditionGroupId        int32            `json:"edition_group_id"`
	ExtraText             *string          `json:"extra_text,omitempty"`
	Extras                []Extras         `json:"extras"`
	Features              []Features       `json:"features"`
	FileAmountPerType     map[string]int32 `json:"file_amount_per_type"`
	FileList              TorrentFileList  `json:"file_list"`
	Grabbed               int64            `json:"grabbed"`
	Id                    int32            `json:"id"`
	// Last time a peer was seen seeding this torrent. Only set when it has no seeders left.
	LastSeededAt  *time.Time      `json:"last_seeded_at,omitempty"`
	Leechers      int64           `json:"leechers"`
	LogChecksum   *LogChecksum    `json:"log_checksum,omitempty"`
	LogDeductions []LogDeduction  `json:"log_deductions,omitempty"`
	LogScore      *int32          `json:"log_score,omitempty"`
	Logs          []string        `json:"logs"`
	Media         TorrentMedia    `json:"media"`
	Mediainfo     *string         `json:"mediainfo,omitempty"`
	PeerStatus    *PeerStatus     `json:"peer_status,omitempty"`
	ReleaseGroup  *string         `json:"release_group,omitempty"`
	ReleaseName   *string         `json:"release_name,omitempty"`
	Reports       []TorrentReport `json:"reports"`
	// When the current user last sent a reseed request for this torrent, if one is still outstanding. Only set when the torrent has no seeders left.
	ReseedRequestSentAt *time.Time `json:"reseed_request_sent_at,omitempty"`
	Seeders             int64      `json:"seeders"`
	Size                int64      `json:"size"`
	StaffChecked        bool       `json:"staff_checked"`
	TimesCompleted      int32      `json:"times_completed"`
	Trumpable           *string    `json:"trumpable,omitempty"`
	UpdatedAt           time.Time  `json:"updated_at"`
	UploadFactor        int32      `json:"upload_factor"`
	UploadMethod        string     `json:"upload_method"`
	UploadedAsAnonymous bool       `json:"uploaded_as_anonymous"`
}
