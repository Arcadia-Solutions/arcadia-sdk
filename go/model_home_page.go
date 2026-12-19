package arcadia

type HomePage struct {
	LatestPostsInThreads     []ForumSearchResult              `json:"latest_posts_in_threads"`
	LatestTitleGroupComments []TitleGroupCommentSearchResult  `json:"latest_title_group_comments"`
	LatestTitleGroupRatings  []TitleGroupRatingWithTitleGroup `json:"latest_title_group_ratings"`
	LatestUploads            []TitleGroupHierarchyLite        `json:"latest_uploads"`
	RecentAnnouncements      []ForumPostAndThreadName         `json:"recent_announcements"`
	SiteHighlights           []SiteHighlightForHome           `json:"site_highlights"`
	Stats                    HomeStats                        `json:"stats"`
}
