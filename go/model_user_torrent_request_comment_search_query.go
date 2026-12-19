package arcadia

// UserTorrentRequestCommentSearchQuery Query of the paginated list of every torrent request comment written by a user.
type UserTorrentRequestCommentSearchQuery struct {
	CreatedById int32 `json:"created_by_id"`
	Page        int32 `json:"page"`
	PageSize    int32 `json:"page_size"`
}
