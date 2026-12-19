package arcadia

type TitleGroupCommentSearchQuery struct {
	Content  *string `json:"content,omitempty"`
	Page     int32   `json:"page"`
	PageSize int32   `json:"page_size"`
}
