package arcadia

type UserSearchOrderBy string

const (
	UserSearchOrderByUsername              UserSearchOrderBy = "username"
	UserSearchOrderByCreatedAt             UserSearchOrderBy = "created_at"
	UserSearchOrderByUploaded              UserSearchOrderBy = "uploaded"
	UserSearchOrderByDownloaded            UserSearchOrderBy = "downloaded"
	UserSearchOrderByTorrents              UserSearchOrderBy = "torrents"
	UserSearchOrderByTitleGroups           UserSearchOrderBy = "title_groups"
	UserSearchOrderByTitleGroupComments    UserSearchOrderBy = "title_group_comments"
	UserSearchOrderByForumPosts            UserSearchOrderBy = "forum_posts"
	UserSearchOrderByForumThreads          UserSearchOrderBy = "forum_threads"
	UserSearchOrderByBonusPoints           UserSearchOrderBy = "bonus_points"
	UserSearchOrderBySeeding               UserSearchOrderBy = "seeding"
	UserSearchOrderByLastSeen              UserSearchOrderBy = "last_seen"
	UserSearchOrderByTitleGroupTagsApplied UserSearchOrderBy = "title_group_tags_applied"
	UserSearchOrderByClass                 UserSearchOrderBy = "class"
)
