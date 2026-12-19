package arcadia

type TorrentDeletionReason string

const (
	TorrentDeletionReasonTrumped   TorrentDeletionReason = "trumped"
	TorrentDeletionReasonDuplicate TorrentDeletionReason = "duplicate"
	TorrentDeletionReasonOther     TorrentDeletionReason = "other"
)
