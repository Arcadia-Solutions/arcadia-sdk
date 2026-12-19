package arcadia

type UserCreatedTorrentRequestVote struct {
	BountyBonusPoints int64 `json:"bounty_bonus_points"`
	BountyUpload      int64 `json:"bounty_upload"`
	TorrentRequestId  int64 `json:"torrent_request_id"`
}
