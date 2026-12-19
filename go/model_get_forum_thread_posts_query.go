package arcadia

type GetForumThreadPostsQuery struct {
	Page     *int32 `json:"page,omitempty"`
	PageSize int32  `json:"page_size"`
	PostId   *int64 `json:"post_id,omitempty"`
	ThreadId int64  `json:"thread_id"`
}
