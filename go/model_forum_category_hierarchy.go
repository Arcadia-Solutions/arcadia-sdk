package arcadia

type ForumCategoryHierarchy struct {
	Id                   int32                       `json:"id"`
	MinimumUserClassName *string                     `json:"minimum_user_class_name,omitempty"`
	Name                 string                      `json:"name"`
	SubCategories        []ForumSubCategoryHierarchy `json:"sub_categories"`
}
