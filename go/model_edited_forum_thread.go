package arcadia

type EditedForumThread struct {
	ForumSubCategoryId int32  `json:"forum_sub_category_id"`
	Id                 int64  `json:"id"`
	Locked             bool   `json:"locked"`
	Name               string `json:"name"`
}
