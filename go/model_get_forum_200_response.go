package arcadia

type GetForum200Response struct {
	Data        ForumOverview `json:"data"`
	SideEffects []SideEffect  `json:"side_effects"`
}
