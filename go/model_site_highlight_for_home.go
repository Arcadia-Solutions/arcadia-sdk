package arcadia

type SiteHighlightForHome struct {
	Alias         string                `json:"alias"`
	ForumThreadId int64                 `json:"forum_thread_id"`
	Id            int32                 `json:"id"`
	ItemId        int64                 `json:"item_id"`
	ItemImage     *string               `json:"item_image,omitempty"`
	ItemType      SiteHighlightItemType `json:"item_type"`
	Position      int32                 `json:"position"`
}
