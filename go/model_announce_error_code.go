package arcadia

// AnnounceErrorCode Announce errors that are reported to the user, the other ones are either client bugs or can't be attributed to a user
type AnnounceErrorCode string

const (
	AnnounceErrorCodeTorrentClientNotInWhitelist AnnounceErrorCode = "torrent_client_not_in_whitelist"
	AnnounceErrorCodeInfoHashNotFound            AnnounceErrorCode = "info_hash_not_found"
	AnnounceErrorCodeTorrentIsDeleted            AnnounceErrorCode = "torrent_is_deleted"
	AnnounceErrorCodePeersPerTorrentPerUserLimit AnnounceErrorCode = "peers_per_torrent_per_user_limit"
	AnnounceErrorCodeSnatchLimitReached          AnnounceErrorCode = "snatch_limit_reached"
	AnnounceErrorCodeInsufficientBonusPoints     AnnounceErrorCode = "insufficient_bonus_points"
)
