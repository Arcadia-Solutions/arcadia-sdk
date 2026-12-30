package arcadia

type SeriesEnriched struct {
	RelatedThreads  []RelatedForumThread    `json:"related_threads"`
	Series          Series                  `json:"series"`
	Tags            map[string]int64        `json:"tags"`
	TitleGroupStats TitleGroupStatsResponse `json:"title_group_stats"`
}
