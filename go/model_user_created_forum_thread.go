package arcadia

type UserCreatedForumThread struct {
	FirstPost          UserCreatedForumPost `json:"first_post"`
	ForumSubCategoryId int32                `json:"forum_sub_category_id"`
	Name               string               `json:"name"`
}
