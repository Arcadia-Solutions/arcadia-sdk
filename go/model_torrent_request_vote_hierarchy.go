package arcadia

import "time"

type TorrentRequestVoteHierarchy struct {
	BountyBonusPoints int64     `json:"bounty_bonus_points"`
	BountyUpload      int64     `json:"bounty_upload"`
	CreatedAt         time.Time `json:"created_at"`
	CreatedBy         UserLite  `json:"created_by"`
	CreatedById       int32     `json:"created_by_id"`
	Id                int64     `json:"id"`
	TorrentRequestId  int64     `json:"torrent_request_id"`
}
