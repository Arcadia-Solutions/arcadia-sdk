package arcadia

// ForumThreadSortBy The value threads within a forum sub-category are sorted by. Defaults to `LatestPost` and is changeable by users with the edit forum sub-category permission.
type ForumThreadSortBy string

const (
	ForumThreadSortByLatestPost  ForumThreadSortBy = "latest_post"
	ForumThreadSortByCreatedAt   ForumThreadSortBy = "created_at"
	ForumThreadSortByName        ForumThreadSortBy = "name"
	ForumThreadSortByPostsAmount ForumThreadSortBy = "posts_amount"
	ForumThreadSortByViewsCount  ForumThreadSortBy = "views_count"
)
