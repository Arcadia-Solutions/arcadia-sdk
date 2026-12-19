package arcadia

type TorrentRequestSearchOrderBy string

const (
	TorrentRequestSearchOrderByUpload      TorrentRequestSearchOrderBy = "upload"
	TorrentRequestSearchOrderByBonusPoints TorrentRequestSearchOrderBy = "bonus_points"
	TorrentRequestSearchOrderByVoters      TorrentRequestSearchOrderBy = "voters"
	TorrentRequestSearchOrderByCreatedAt   TorrentRequestSearchOrderBy = "created_at"
	TorrentRequestSearchOrderByRequestedBy TorrentRequestSearchOrderBy = "requested_by"
	TorrentRequestSearchOrderByFilledAt    TorrentRequestSearchOrderBy = "filled_at"
	TorrentRequestSearchOrderByFilledBy    TorrentRequestSearchOrderBy = "filled_by"
)
