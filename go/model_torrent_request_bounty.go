package arcadia

type TorrentRequestBounty struct {
	BonusPoints int64 `json:"bonus_points"`
	Upload      int64 `json:"upload"`
}
