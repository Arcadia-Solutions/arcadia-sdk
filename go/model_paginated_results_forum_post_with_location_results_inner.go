package arcadia

import "time"

// PaginatedResultsForumPostWithLocationResultsInner A forum post displayed outside of its thread: it carries the thread, sub category and category it was written in.
type PaginatedResultsForumPostWithLocationResultsInner struct {
	Content       string         `json:"content"`
	CreatedAt     time.Time      `json:"created_at"`
	CreatedBy     UserLiteAvatar `json:"created_by"`
	ForumThreadId int64          `json:"forum_thread_id"`
	Id            int64          `json:"id"`
	Locked        bool           `json:"locked"`
	// Only filled when reading the posts of a thread; empty everywhere else.
	Reactions       []ContentReaction `json:"reactions"`
	Sticky          bool              `json:"sticky"`
	UpdatedAt       time.Time         `json:"updated_at"`
	CategoryId      int32             `json:"category_id"`
	CategoryName    string            `json:"category_name"`
	SubCategoryId   int32             `json:"sub_category_id"`
	SubCategoryName string            `json:"sub_category_name"`
	ThreadName      string            `json:"thread_name"`
}
