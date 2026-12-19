package arcadia

import "time"

type PaginatedResultsTorrentActivityAndUserResultsInner struct {
	BonusPoints        int64      `json:"bonus_points"`
	CompletedAt        *time.Time `json:"completed_at,omitempty"`
	Downloaded         int64      `json:"downloaded"`
	FirstSeenSeedingAt *time.Time `json:"first_seen_seeding_at,omitempty"`
	GrabbedAt          *time.Time `json:"grabbed_at,omitempty"`
	LastSeenSeedingAt  *time.Time `json:"last_seen_seeding_at,omitempty"`
	RealDownloaded     int64      `json:"real_downloaded"`
	RealUploaded       int64      `json:"real_uploaded"`
	Seeder             bool       `json:"seeder"`
	TotalSeedTime      int64      `json:"total_seed_time"`
	Uploaded           int64      `json:"uploaded"`
	User               UserLite   `json:"user"`
}
