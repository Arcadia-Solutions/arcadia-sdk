package arcadia

import "time"

// PaginatedResultsTorrentRequestCommentWithLocationResultsInner A torrent request comment displayed outside of its torrent request: it carries the title group the request was made for.
type PaginatedResultsTorrentRequestCommentWithLocationResultsInner struct {
	Content          string         `json:"content"`
	CreatedAt        time.Time      `json:"created_at"`
	CreatedBy        UserLiteAvatar `json:"created_by"`
	CreatedById      int32          `json:"created_by_id"`
	Id               int64          `json:"id"`
	TorrentRequestId int64          `json:"torrent_request_id"`
	UpdatedAt        time.Time      `json:"updated_at"`
	TitleGroupId     int32          `json:"title_group_id"`
	TitleGroupName   string         `json:"title_group_name"`
}
