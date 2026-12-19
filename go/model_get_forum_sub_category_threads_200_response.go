package arcadia

type GetForumSubCategoryThreads200Response struct {
	Data        ForumSubCategoryHierarchy `json:"data"`
	SideEffects []SideEffect              `json:"side_effects"`
}
