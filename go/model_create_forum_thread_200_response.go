package arcadia

type CreateForumThread200Response struct {
	Data        ForumThread  `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
