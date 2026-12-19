package arcadia

type GetForumPostReactionUsers200Response struct {
	Data        []ForumPostReactionUsers `json:"data"`
	SideEffects []SideEffect             `json:"side_effects"`
}
