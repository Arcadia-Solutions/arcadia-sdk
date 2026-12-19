package arcadia

import "time"

type PaginatedResultsForumSearchResultResultsInner struct {
	CategoryId            int32     `json:"category_id"`
	CategoryName          string    `json:"category_name"`
	Post                  string    `json:"post"`
	PostCreatedAt         time.Time `json:"post_created_at"`
	PostCreatedById       int32     `json:"post_created_by_id"`
	PostCreatedByUsername string    `json:"post_created_by_username"`
	PostId                int64     `json:"post_id"`
	SubCategoryId         int32     `json:"sub_category_id"`
	SubCategoryName       string    `json:"sub_category_name"`
	ThreadId              int64     `json:"thread_id"`
	ThreadName            string    `json:"thread_name"`
}
