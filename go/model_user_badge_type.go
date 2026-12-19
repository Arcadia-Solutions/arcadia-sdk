package arcadia

type UserBadgeType string

const (
	UserBadgeTypeManual              UserBadgeType = "manual"
	UserBadgeTypeTorrentsUploaded    UserBadgeType = "torrents_uploaded"
	UserBadgeTypeForumPosts          UserBadgeType = "forum_posts"
	UserBadgeTypeForumThreads        UserBadgeType = "forum_threads"
	UserBadgeTypeAdventCalendarDoors UserBadgeType = "advent_calendar_doors"
	UserBadgeTypeAccountAge          UserBadgeType = "account_age"
	UserBadgeTypeTitleGroupRatings   UserBadgeType = "title_group_ratings"
)
