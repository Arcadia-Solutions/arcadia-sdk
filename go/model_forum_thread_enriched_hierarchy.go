package arcadia

import "time"

type ForumThreadEnrichedHierarchy struct {
	CreatedAt            time.Time           `json:"created_at"`
	CreatedById          int32               `json:"created_by_id"`
	ForumCategoryId      int32               `json:"forum_category_id"`
	ForumCategoryName    string              `json:"forum_category_name"`
	ForumSubCategoryId   int32               `json:"forum_sub_category_id"`
	ForumSubCategoryName string              `json:"forum_sub_category_name"`
	Id                   int64               `json:"id"`
	IsSubscribed         bool                `json:"is_subscribed"`
	Locked               bool                `json:"locked"`
	Name                 string              `json:"name"`
	Pinned               bool                `json:"pinned"`
	PostsAmount          int64               `json:"posts_amount"`
	ViewsCount           int64               `json:"views_count"`
	Poll                 *ForumPollHierarchy `json:"poll,omitempty"`
}
