package arcadia

type CreateForumPollVote201Response struct {
	Data        ForumPollHierarchy `json:"data"`
	SideEffects []SideEffect       `json:"side_effects"`
}
