package arcadia

type TorrentSearchOrderByColumn string

const (
	TorrentSearchOrderByColumnTorrentCreatedAt              TorrentSearchOrderByColumn = "torrent_created_at"
	TorrentSearchOrderByColumnTorrentSize                   TorrentSearchOrderByColumn = "torrent_size"
	TorrentSearchOrderByColumnTorrentSnatchedAt             TorrentSearchOrderByColumn = "torrent_snatched_at"
	TorrentSearchOrderByColumnTitleGroupOriginalReleaseDate TorrentSearchOrderByColumn = "title_group_original_release_date"
	TorrentSearchOrderByColumnTorrentSeeders                TorrentSearchOrderByColumn = "torrent_seeders"
	TorrentSearchOrderByColumnTorrentLeechers               TorrentSearchOrderByColumn = "torrent_leechers"
	TorrentSearchOrderByColumnTorrentSnatched               TorrentSearchOrderByColumn = "torrent_snatched"
	TorrentSearchOrderByColumnTorrentBonusPointsSnatchCost  TorrentSearchOrderByColumn = "torrent_bonus_points_snatch_cost"
	TorrentSearchOrderByColumnTitleGroupUserRatingAverage   TorrentSearchOrderByColumn = "title_group_user_rating_average"
	TorrentSearchOrderByColumnTitleGroupUserRatingCount     TorrentSearchOrderByColumn = "title_group_user_rating_count"
	TorrentSearchOrderByColumnTitleGroupPublicRating        TorrentSearchOrderByColumn = "title_group_public_rating"
	TorrentSearchOrderByColumnTitleGroupPublicRatingVotes   TorrentSearchOrderByColumn = "title_group_public_rating_votes"
)
