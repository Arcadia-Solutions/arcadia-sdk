package arcadia

type ForumStatsResponse struct {
	AveragePostLength     float64               `json:"average_post_length"`
	AveragePostsPerThread float64               `json:"average_posts_per_thread"`
	Data                  []ForumStatsDataPoint `json:"data"`
	TotalContentLength    int64                 `json:"total_content_length"`
	TotalPostsCreated     int64                 `json:"total_posts_created"`
	TotalThreadsCreated   int64                 `json:"total_threads_created"`
	UniquePosters         int64                 `json:"unique_posters"`
	UniqueThreadCreators  int64                 `json:"unique_thread_creators"`
}
