package arcadia

type EditSiteHighlight struct {
	Alias                       *string                `json:"alias,omitempty"`
	Enabled                     *bool                  `json:"enabled,omitempty"`
	ForumThreadId               *int64                 `json:"forum_thread_id,omitempty"`
	ItemId                      *int64                 `json:"item_id,omitempty"`
	ItemType                    *SiteHighlightItemType `json:"item_type,omitempty"`
	Position                    *int32                 `json:"position,omitempty"`
	RemovePreviousRelatedThread bool                   `json:"remove_previous_related_thread"`
}
