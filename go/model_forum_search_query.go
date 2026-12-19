package arcadia

type ForumSearchQuery struct {
	Page       int32   `json:"page"`
	PageSize   int32   `json:"page_size"`
	ThreadName *string `json:"thread_name,omitempty"`
}
