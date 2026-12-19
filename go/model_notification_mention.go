package arcadia

import "time"

// NotificationMention An @username in a forum post or a comment
type NotificationMention struct {
	CreatedAt time.Time `json:"created_at"`
	// exactly one of the forum post, title group comment and torrent request comment is set, along with its parent's id
	ForumPostId   *int64   `json:"forum_post_id,omitempty"`
	ForumThreadId *int64   `json:"forum_thread_id,omitempty"`
	Id            int64    `json:"id"`
	MentionedBy   UserLite `json:"mentioned_by"`
	// the forum thread's name, or the title group's name for comments
	ParentName              string `json:"parent_name"`
	ReadStatus              bool   `json:"read_status"`
	TitleGroupCommentId     *int64 `json:"title_group_comment_id,omitempty"`
	TitleGroupId            *int32 `json:"title_group_id,omitempty"`
	TorrentRequestCommentId *int64 `json:"torrent_request_comment_id,omitempty"`
	TorrentRequestId        *int64 `json:"torrent_request_id,omitempty"`
}
