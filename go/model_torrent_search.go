package arcadia

type TorrentSearch struct {
	ArtistId               *int64       `json:"artist_id,omitempty"`
	CollageId              *int32       `json:"collage_id,omitempty"`
	EditionGroupBookFormat []BookFormat `json:"edition_group_book_format,omitempty"`
	// hyphens and spaces are ignored
	EditionGroupIsbn13 *string                    `json:"edition_group_isbn_13,omitempty"`
	EditionGroupName   *string                    `json:"edition_group_name,omitempty"`
	EditionGroupSource []Source                   `json:"edition_group_source,omitempty"`
	OrderByColumn      TorrentSearchOrderByColumn `json:"order_by_column"`
	OrderByDirection   OrderByDirection           `json:"order_by_direction"`
	// the domain of the website whose ratings are sorted by with `title_group_public_rating` or `title_group_public_rating_votes`, ignored otherwise
	OrderByPublicRatingDomain    *string              `json:"order_by_public_rating_domain,omitempty"`
	Page                         int64                `json:"page"`
	PageSize                     int64                `json:"page_size"`
	SeriesId                     *int64               `json:"series_id,omitempty"`
	TitleGroupCategory           []TitleGroupCategory `json:"title_group_category,omitempty"`
	TitleGroupContentType        []ContentType        `json:"title_group_content_type,omitempty"`
	TitleGroupIncludeEmptyGroups bool                 `json:"title_group_include_empty_groups"`
	TitleGroupName               *string              `json:"title_group_name,omitempty"`
	TitleGroupTags               *string              `json:"title_group_tags,omitempty"`
	TorrentCreatedById           *int32               `json:"torrent_created_by_id,omitempty"`
	// resolved into `torrent_created_by_id` by the search handler
	TorrentCreatedByUsername *string `json:"torrent_created_by_username,omitempty"`
	// only the torrents this user has a confirmed hit and run on
	TorrentHitAndRunById *int32     `json:"torrent_hit_and_run_by_id,omitempty"`
	TorrentLanguage      []Language `json:"torrent_language,omitempty"`
	TorrentReported      *bool      `json:"torrent_reported,omitempty"`
	TorrentSnatchedById  *int32     `json:"torrent_snatched_by_id,omitempty"`
	// resolved into `torrent_snatched_by_id` by the search handler
	TorrentSnatchedByUsername *string           `json:"torrent_snatched_by_username,omitempty"`
	TorrentStaffChecked       *bool             `json:"torrent_staff_checked,omitempty"`
	TorrentTrumpable          *bool             `json:"torrent_trumpable,omitempty"`
	TorrentVideoResolution    []VideoResolution `json:"torrent_video_resolution,omitempty"`
	UserIdBookmarks           *int64            `json:"user_id_bookmarks,omitempty"`
}
