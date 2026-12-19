package arcadia

type ReorderForumSubCategories struct {
	ForumCategoryId int32                          `json:"forum_category_id"`
	SubCategories   []ReorderForumSubCategoryEntry `json:"sub_categories"`
}
