package arcadia

// UserTitleGroupCommentSearchQuery Query of the paginated list of every title group comment written by a user.
type UserTitleGroupCommentSearchQuery struct {
	CreatedById int32 `json:"created_by_id"`
	Page        int32 `json:"page"`
	PageSize    int32 `json:"page_size"`
}
