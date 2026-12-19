package arcadia

type SearchTorrentRequestsQuery struct {
	IncludeFilled    bool                        `json:"include_filled"`
	OrderBy          TorrentRequestSearchOrderBy `json:"order_by"`
	OrderByDirection OrderByDirection            `json:"order_by_direction"`
	Page             *int64                      `json:"page,omitempty"`
	PageSize         *int64                      `json:"page_size,omitempty"`
	Tags             []string                    `json:"tags,omitempty"`
	TitleGroupName   *string                     `json:"title_group_name,omitempty"`
}
