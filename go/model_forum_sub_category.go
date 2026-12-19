package arcadia

import "time"

type ForumSubCategory struct {
	CreatedAt       time.Time `json:"created_at"`
	CreatedById     int32     `json:"created_by_id"`
	ForumCategoryId int32     `json:"forum_category_id"`
	Id              int32     `json:"id"`
	// only users of this class or of a class promoted from it see the sub category, every class when null
	MinimumUserClassName *string                  `json:"minimum_user_class_name,omitempty"`
	Name                 string                   `json:"name"`
	NewThreadsRestricted bool                     `json:"new_threads_restricted"`
	PostsAmount          int64                    `json:"posts_amount"`
	SortOrder            int32                    `json:"sort_order"`
	ThreadSortBy         ForumThreadSortBy        `json:"thread_sort_by"`
	ThreadSortDirection  ForumThreadSortDirection `json:"thread_sort_direction"`
	ThreadsAmount        int64                    `json:"threads_amount"`
}
