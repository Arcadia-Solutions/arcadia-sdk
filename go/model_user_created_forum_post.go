package arcadia

type UserCreatedForumPost struct {
	Content       string `json:"content"`
	ForumThreadId int64  `json:"forum_thread_id"`
}
