package arcadia

import "time"

type TorrentClient struct {
	Agent          string    `json:"agent"`
	FirstSeenAt    time.Time `json:"first_seen_at"`
	Ip             string    `json:"ip"`
	LastSeenAt     time.Time `json:"last_seen_at"`
	Port           int32     `json:"port"`
	RealDownloaded int64     `json:"real_downloaded"`
	RealUploaded   int64     `json:"real_uploaded"`
}
