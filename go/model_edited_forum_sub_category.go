package arcadia

type EditedForumSubCategory struct {
	AllowedUserIds       []int32                  `json:"allowed_user_ids"`
	Id                   int32                    `json:"id"`
	MinimumUserClassName *string                  `json:"minimum_user_class_name,omitempty"`
	Name                 string                   `json:"name"`
	NewThreadsRestricted bool                     `json:"new_threads_restricted"`
	ThreadSortBy         ForumThreadSortBy        `json:"thread_sort_by"`
	ThreadSortDirection  ForumThreadSortDirection `json:"thread_sort_direction"`
}
