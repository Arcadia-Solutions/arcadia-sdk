package arcadia

type EditForumPost200Response struct {
	Data        ForumPost    `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
