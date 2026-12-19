package arcadia

import "time"

type PaginatedResultsForumPostHierarchyResultsInner struct {
	Content       string         `json:"content"`
	CreatedAt     time.Time      `json:"created_at"`
	CreatedBy     UserLiteAvatar `json:"created_by"`
	ForumThreadId int64          `json:"forum_thread_id"`
	Id            int64          `json:"id"`
	Locked        bool           `json:"locked"`
	// Only filled when reading the posts of a thread; empty everywhere else.
	Reactions []ContentReaction `json:"reactions"`
	Sticky    bool              `json:"sticky"`
	UpdatedAt time.Time         `json:"updated_at"`
}
