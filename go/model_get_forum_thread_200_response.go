package arcadia

type GetForumThread200Response struct {
	Data        ForumThreadEnrichedHierarchy `json:"data"`
	SideEffects []SideEffect                 `json:"side_effects"`
}
