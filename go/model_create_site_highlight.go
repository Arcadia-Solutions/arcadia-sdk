package arcadia

type CreateSiteHighlight struct {
	Alias         string                `json:"alias"`
	Enabled       bool                  `json:"enabled"`
	ForumThreadId int64                 `json:"forum_thread_id"`
	ItemId        int64                 `json:"item_id"`
	ItemType      SiteHighlightItemType `json:"item_type"`
	Position      int32                 `json:"position"`
}
