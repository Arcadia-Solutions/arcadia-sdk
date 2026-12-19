package arcadia

type UserCreatedForumSubCategory struct {
	AllowedUserIds       []int32 `json:"allowed_user_ids"`
	ForumCategoryId      int32   `json:"forum_category_id"`
	MinimumUserClassName *string `json:"minimum_user_class_name,omitempty"`
	Name                 string  `json:"name"`
	NewThreadsRestricted bool    `json:"new_threads_restricted"`
}
