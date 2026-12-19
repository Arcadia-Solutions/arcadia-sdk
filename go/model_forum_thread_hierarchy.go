package arcadia

import "time"

type ForumThreadHierarchy struct {
	CreatedAt   time.Time           `json:"created_at"`
	CreatedBy   UserLite            `json:"created_by"`
	EverOpened  bool                `json:"ever_opened"`
	HasNewPosts bool                `json:"has_new_posts"`
	Id          int64               `json:"id"`
	LatestPost  ForumThreadPostLite `json:"latest_post"`
	Locked      bool                `json:"locked"`
	Name        string              `json:"name"`
	Pinned      bool                `json:"pinned"`
	PostsAmount int64               `json:"posts_amount"`
	ViewsCount  int64               `json:"views_count"`
}
