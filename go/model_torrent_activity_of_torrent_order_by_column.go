package arcadia

type TorrentActivityOfTorrentOrderByColumn string

const (
	TorrentActivityOfTorrentOrderByColumnUsername           TorrentActivityOfTorrentOrderByColumn = "username"
	TorrentActivityOfTorrentOrderByColumnSeeder             TorrentActivityOfTorrentOrderByColumn = "seeder"
	TorrentActivityOfTorrentOrderByColumnUploaded           TorrentActivityOfTorrentOrderByColumn = "uploaded"
	TorrentActivityOfTorrentOrderByColumnRealUploaded       TorrentActivityOfTorrentOrderByColumn = "real_uploaded"
	TorrentActivityOfTorrentOrderByColumnDownloaded         TorrentActivityOfTorrentOrderByColumn = "downloaded"
	TorrentActivityOfTorrentOrderByColumnRealDownloaded     TorrentActivityOfTorrentOrderByColumn = "real_downloaded"
	TorrentActivityOfTorrentOrderByColumnTotalSeedTime      TorrentActivityOfTorrentOrderByColumn = "total_seed_time"
	TorrentActivityOfTorrentOrderByColumnBonusPoints        TorrentActivityOfTorrentOrderByColumn = "bonus_points"
	TorrentActivityOfTorrentOrderByColumnGrabbedAt          TorrentActivityOfTorrentOrderByColumn = "grabbed_at"
	TorrentActivityOfTorrentOrderByColumnCompletedAt        TorrentActivityOfTorrentOrderByColumn = "completed_at"
	TorrentActivityOfTorrentOrderByColumnFirstSeenSeedingAt TorrentActivityOfTorrentOrderByColumn = "first_seen_seeding_at"
	TorrentActivityOfTorrentOrderByColumnLastSeenSeedingAt  TorrentActivityOfTorrentOrderByColumn = "last_seen_seeding_at"
)
