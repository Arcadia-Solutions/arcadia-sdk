package arcadia

type ForumSubCategoryHierarchy struct {
	// only filled for users who can edit the sub category
	AllowedUsers         []UserLite               `json:"allowed_users,omitempty"`
	Category             ForumCategoryLite        `json:"category"`
	Id                   int32                    `json:"id"`
	IsAllowedPoster      bool                     `json:"is_allowed_poster"`
	IsSubscribed         bool                     `json:"is_subscribed"`
	LatestPostInThread   *ForumThreadPostLite     `json:"latest_post_in_thread,omitempty"`
	MinimumUserClassName *string                  `json:"minimum_user_class_name,omitempty"`
	Name                 string                   `json:"name"`
	NewThreadsRestricted bool                     `json:"new_threads_restricted"`
	PostsAmount          int64                    `json:"posts_amount"`
	ThreadSortBy         ForumThreadSortBy        `json:"thread_sort_by"`
	ThreadSortDirection  ForumThreadSortDirection `json:"thread_sort_direction"`
	Threads              []ForumThreadHierarchy   `json:"threads,omitempty"`
	ThreadsAmount        int64                    `json:"threads_amount"`
}
