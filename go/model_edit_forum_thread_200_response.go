package arcadia

type EditForumThread200Response struct {
	Data        ForumThreadEnriched `json:"data"`
	SideEffects []SideEffect        `json:"side_effects"`
}
