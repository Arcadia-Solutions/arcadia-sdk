package arcadia

import "time"

// PublicUser A user's profile as seen by another user. Every statistic that the user can hide with their paranoia settings is optional, and is set to `None` when the requesting user is not allowed to see it.
type PublicUser struct {
	ArtistComments      *int64                 `json:"artist_comments,omitempty"`
	Avatar              *string                `json:"avatar,omitempty"`
	AverageSeedingTime  *int64                 `json:"average_seeding_time,omitempty"`
	Banned              bool                   `json:"banned"`
	BonusPoints         *int64                 `json:"bonus_points,omitempty"`
	ClassLocked         bool                   `json:"class_locked"`
	ClassName           string                 `json:"class_name"`
	CollagesStarted     *int64                 `json:"collages_started,omitempty"`
	CreatedAt           *time.Time             `json:"created_at,omitempty"`
	CustomTitle         *string                `json:"custom_title,omitempty"`
	Description         string                 `json:"description"`
	Downloaded          *int64                 `json:"downloaded,omitempty"`
	EditionGroups       *int32                 `json:"edition_groups,omitempty"`
	ForumPosts          *int32                 `json:"forum_posts,omitempty"`
	ForumThreads        *int32                 `json:"forum_threads,omitempty"`
	Id                  int32                  `json:"id"`
	Invitations         *int32                 `json:"invitations,omitempty"`
	Invited             *int64                 `json:"invited,omitempty"`
	LastSeen            *time.Time             `json:"last_seen,omitempty"`
	Leeching            *int32                 `json:"leeching,omitempty"`
	ParanoiaHiddenLists []HideableUserList     `json:"paranoia_hidden_lists"`
	ParanoiaHiddenStats []DisplayableUserStats `json:"paranoia_hidden_stats"`
	RealDownloaded      *int64                 `json:"real_downloaded,omitempty"`
	RealUploaded        *int64                 `json:"real_uploaded,omitempty"`
	RequestComments     *int32                 `json:"request_comments,omitempty"`
	RequestsFilled      *int64                 `json:"requests_filled,omitempty"`
	RequestsVoted       *int64                 `json:"requests_voted,omitempty"`
	Seeding             *int32                 `json:"seeding,omitempty"`
	SeedingSize         *int64                 `json:"seeding_size,omitempty"`
	Snatched            *int32                 `json:"snatched,omitempty"`
	TitleGroupComments  *int32                 `json:"title_group_comments,omitempty"`
	TitleGroupRatings   *int32                 `json:"title_group_ratings,omitempty"`
	TitleGroups         *int32                 `json:"title_groups,omitempty"`
	Torrents            *int32                 `json:"torrents,omitempty"`
	Uploaded            *int64                 `json:"uploaded,omitempty"`
	Username            string                 `json:"username"`
	Warned              bool                   `json:"warned"`
}
