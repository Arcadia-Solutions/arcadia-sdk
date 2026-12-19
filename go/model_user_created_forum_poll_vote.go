package arcadia

type UserCreatedForumPollVote struct {
	ForumPollId       int64  `json:"forum_poll_id"`
	ForumPollOptionId *int64 `json:"forum_poll_option_id,omitempty"`
}
