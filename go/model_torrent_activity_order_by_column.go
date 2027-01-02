package arcadia

type TorrentActivityOrderByColumn string

const (
	TorrentActivityOrderByColumnGrabbedAt          TorrentActivityOrderByColumn = "grabbed_at"
	TorrentActivityOrderByColumnTotalSeedTime      TorrentActivityOrderByColumn = "total_seed_time"
	TorrentActivityOrderByColumnUploaded           TorrentActivityOrderByColumn = "uploaded"
	TorrentActivityOrderByColumnDownloaded         TorrentActivityOrderByColumn = "downloaded"
	TorrentActivityOrderByColumnTorrentSize        TorrentActivityOrderByColumn = "torrent_size"
	TorrentActivityOrderByColumnTorrentSeeders     TorrentActivityOrderByColumn = "torrent_seeders"
	TorrentActivityOrderByColumnBonusPoints        TorrentActivityOrderByColumn = "bonus_points"
	TorrentActivityOrderByColumnBonusPointsPerDay  TorrentActivityOrderByColumn = "bonus_points_per_day"
	TorrentActivityOrderByColumnFirstSeenSeedingAt TorrentActivityOrderByColumn = "first_seen_seeding_at"
	TorrentActivityOrderByColumnLastSeenSeedingAt  TorrentActivityOrderByColumn = "last_seen_seeding_at"
)
