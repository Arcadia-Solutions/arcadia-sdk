package arcadia

type SeriesEnriched struct {
	RelatedThreads  []RelatedForumThread    `json:"related_threads"`
	Series          Series                  `json:"series"`
	TitleGroupStats TitleGroupStatsResponse `json:"title_group_stats"`
}
