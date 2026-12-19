package arcadia

// ForumSubCategoryThreadsOrderByColumn Column a user sorts the threads of a forum sub-category by
type ForumSubCategoryThreadsOrderByColumn string

const (
	ForumSubCategoryThreadsOrderByColumnName        ForumSubCategoryThreadsOrderByColumn = "name"
	ForumSubCategoryThreadsOrderByColumnCreatedAt   ForumSubCategoryThreadsOrderByColumn = "created_at"
	ForumSubCategoryThreadsOrderByColumnLatestPost  ForumSubCategoryThreadsOrderByColumn = "latest_post"
	ForumSubCategoryThreadsOrderByColumnPostsAmount ForumSubCategoryThreadsOrderByColumn = "posts_amount"
	ForumSubCategoryThreadsOrderByColumnViewsCount  ForumSubCategoryThreadsOrderByColumn = "views_count"
)
