package arcadia

import "time"

type SiteHighlight struct {
	Alias         string                `json:"alias"`
	CreatedAt     time.Time             `json:"created_at"`
	CreatedById   int32                 `json:"created_by_id"`
	Enabled       bool                  `json:"enabled"`
	ForumThreadId int64                 `json:"forum_thread_id"`
	Id            int32                 `json:"id"`
	ItemId        int64                 `json:"item_id"`
	ItemType      SiteHighlightItemType `json:"item_type"`
	Position      int32                 `json:"position"`
}
