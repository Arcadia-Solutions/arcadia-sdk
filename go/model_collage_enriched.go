package arcadia

type CollageEnriched struct {
	Collage         Collage                 `json:"collage"`
	IsSubscribed    bool                    `json:"is_subscribed"`
	TitleGroupStats TitleGroupStatsResponse `json:"title_group_stats"`
}
