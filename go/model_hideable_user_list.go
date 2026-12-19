package arcadia

// HideableUserList User information displayed as a list, that a user can hide with their paranoia settings. Each variant matches the [`DisplayableUserStats`] variant counting the same information: a list is hidden as soon as its count is hidden.
type HideableUserList string

const (
	HideableUserListTorrents           HideableUserList = "torrents"
	HideableUserListSnatched           HideableUserList = "snatched"
	HideableUserListForumPosts         HideableUserList = "forum_posts"
	HideableUserListTitleGroupComments HideableUserList = "title_group_comments"
	HideableUserListRequestComments    HideableUserList = "request_comments"
	HideableUserListTitleGroupRatings  HideableUserList = "title_group_ratings"
)
