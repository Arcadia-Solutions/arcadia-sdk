package arcadia

type ForumOverview struct {
	ForumCategories      []ForumCategoryHierarchy `json:"forum_categories"`
	LatestPostsInThreads []ForumSearchResult      `json:"latest_posts_in_threads"`
}
