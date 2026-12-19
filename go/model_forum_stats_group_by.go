package arcadia

type ForumStatsGroupBy string

const (
	ForumStatsGroupByNone        ForumStatsGroupBy = "none"
	ForumStatsGroupByCategory    ForumStatsGroupBy = "category"
	ForumStatsGroupBySubCategory ForumStatsGroupBy = "sub_category"
	ForumStatsGroupByThread      ForumStatsGroupBy = "thread"
	ForumStatsGroupByUser        ForumStatsGroupBy = "user"
	ForumStatsGroupByUserClass   ForumStatsGroupBy = "user_class"
)
