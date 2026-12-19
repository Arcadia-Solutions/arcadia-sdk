package arcadia

type ForumPollOptionResult struct {
	Content     string `json:"content"`
	Id          int64  `json:"id"`
	VotesAmount *int64 `json:"votes_amount,omitempty"`
}
