package arcadia

import "time"

// PaginatedResultsTitleGroupCommentWithLocationResultsInner A title group comment displayed outside of its title group: it carries the title group it was written on.
type PaginatedResultsTitleGroupCommentWithLocationResultsInner struct {
	AnswersToCommentId *int64 `json:"answers_to_comment_id,omitempty"`
	// the rating the author gave to the title group, if they rated it
	AuthorRating      *int32         `json:"author_rating,omitempty"`
	Content           string         `json:"content"`
	CreatedAt         time.Time      `json:"created_at"`
	CreatedBy         UserLiteAvatar `json:"created_by"`
	CreatedById       int32          `json:"created_by_id"`
	Id                int64          `json:"id"`
	Locked            bool           `json:"locked"`
	RefersToTorrentId *int32         `json:"refers_to_torrent_id,omitempty"`
	TitleGroupId      int32          `json:"title_group_id"`
	UpdatedAt         time.Time      `json:"updated_at"`
	TitleGroupName    string         `json:"title_group_name"`
}
