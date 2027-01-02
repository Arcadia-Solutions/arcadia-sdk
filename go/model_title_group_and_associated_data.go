package arcadia

type TitleGroupAndAssociatedData struct {
	AffiliatedArtists      []AffiliatedArtistHierarchy `json:"affiliated_artists"`
	AffiliatedEntities     []AffiliatedEntityHierarchy `json:"affiliated_entities"`
	BookmarkId             *int64                      `json:"bookmark_id,omitempty"`
	Collages               []TitleGroupCollage         `json:"collages"`
	EditionGroups          []EditionGroupHierarchy     `json:"edition_groups"`
	InSameMasterGroup      []MasterGroupEntry          `json:"in_same_master_group"`
	IsSubscribedToComments bool                        `json:"is_subscribed_to_comments"`
	IsSubscribedToTorrents bool                        `json:"is_subscribed_to_torrents"`
	MasterGroup            *MasterGroup                `json:"master_group,omitempty"`
	// the requesting user's rating of this title group
	OwnRating          *TitleGroupRating             `json:"own_rating,omitempty"`
	RelatedThreads     []RelatedForumThread          `json:"related_threads"`
	Series             *SeriesLite                   `json:"series,omitempty"`
	SimilarTitleGroups []SimilarTitleGroupLite       `json:"similar_title_groups"`
	TitleGroup         TitleGroup                    `json:"title_group"`
	TitleGroupComments []TitleGroupCommentHierarchy  `json:"title_group_comments"`
	TorrentRequests    []TorrentRequestHierarchyLite `json:"torrent_requests"`
}
