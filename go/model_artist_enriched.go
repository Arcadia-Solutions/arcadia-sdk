package arcadia

type ArtistEnriched struct {
	Artist                    Artist                  `json:"artist"`
	IsSubscribedToTitleGroups bool                    `json:"is_subscribed_to_title_groups"`
	RelatedThreads            []RelatedForumThread    `json:"related_threads"`
	Tags                      map[string]int64        `json:"tags"`
	TitleGroupStats           TitleGroupStatsResponse `json:"title_group_stats"`
}
