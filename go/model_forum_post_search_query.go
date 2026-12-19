package arcadia

// ForumPostSearchQuery Query of the paginated list of every forum post written by a user.
type ForumPostSearchQuery struct {
	CreatedById int32 `json:"created_by_id"`
	Page        int32 `json:"page"`
	PageSize    int32 `json:"page_size"`
}
