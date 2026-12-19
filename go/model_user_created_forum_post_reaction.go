package arcadia

type UserCreatedForumPostReaction struct {
	EmojiId     int32 `json:"emoji_id"`
	ForumPostId int64 `json:"forum_post_id"`
}
