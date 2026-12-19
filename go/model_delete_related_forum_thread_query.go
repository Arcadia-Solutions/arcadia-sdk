package arcadia

type DeleteRelatedForumThreadQuery struct {
	ForumThreadId int64                 `json:"forum_thread_id"`
	ItemId        int64                 `json:"item_id"`
	ItemType      SiteHighlightItemType `json:"item_type"`
}
