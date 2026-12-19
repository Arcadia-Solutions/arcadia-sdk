package arcadia

type GetForumCategory200Response struct {
	Data        ForumCategoryEnriched `json:"data"`
	SideEffects []SideEffect          `json:"side_effects"`
}
