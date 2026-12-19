package arcadia

import "time"

// PaginatedResultsUserSearchResultResultsInner A user as seen in the user search. Like in [`PublicUser`], every statistic that the user can hide with their paranoia settings is set to `None` when the requesting user may not see it.
type PaginatedResultsUserSearchResultResultsInner struct {
	Avatar                *string                `json:"avatar,omitempty"`
	Banned                bool                   `json:"banned"`
	BonusPoints           *int64                 `json:"bonus_points,omitempty"`
	ClassName             string                 `json:"class_name"`
	CreatedAt             *time.Time             `json:"created_at,omitempty"`
	Downloaded            *int64                 `json:"downloaded,omitempty"`
	ForumPosts            *int32                 `json:"forum_posts,omitempty"`
	ForumThreads          *int32                 `json:"forum_threads,omitempty"`
	Id                    int32                  `json:"id"`
	LastSeen              *time.Time             `json:"last_seen,omitempty"`
	ParanoiaHiddenStats   []DisplayableUserStats `json:"paranoia_hidden_stats"`
	Seeding               *int32                 `json:"seeding,omitempty"`
	TitleGroupComments    *int32                 `json:"title_group_comments,omitempty"`
	TitleGroupTagsApplied int64                  `json:"title_group_tags_applied"`
	TitleGroups           *int32                 `json:"title_groups,omitempty"`
	Torrents              *int32                 `json:"torrents,omitempty"`
	Uploaded              *int64                 `json:"uploaded,omitempty"`
	Username              string                 `json:"username"`
	Warned                bool                   `json:"warned"`
}
