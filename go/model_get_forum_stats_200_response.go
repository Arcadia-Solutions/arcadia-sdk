package arcadia

type GetForumStats200Response struct {
	Data        ForumStatsResponse `json:"data"`
	SideEffects []SideEffect       `json:"side_effects"`
}
