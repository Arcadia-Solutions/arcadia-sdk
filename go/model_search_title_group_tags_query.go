package arcadia

type SearchTitleGroupTagsQuery struct {
	Name             string                           `json:"name"`
	OrderByColumn    TitleGroupTagSearchOrderByColumn `json:"order_by_column"`
	OrderByDirection OrderByDirection                 `json:"order_by_direction"`
	Page             int32                            `json:"page"`
	PageSize         int32                            `json:"page_size"`
	// when true, the deleted tags are returned alongside the live ones
	ShowDeleted bool `json:"show_deleted"`
}
