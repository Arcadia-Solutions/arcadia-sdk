package arcadia

type UserCreatedForumPoll struct {
	ForumThreadId int64    `json:"forum_thread_id"`
	Options       []string `json:"options"`
	Question      string   `json:"question"`
}
