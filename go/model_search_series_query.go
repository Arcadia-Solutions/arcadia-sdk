package arcadia

type SearchSeriesQuery struct {
	Name             *string                   `json:"name,omitempty"`
	OrderByColumn    SeriesSearchOrderByColumn `json:"order_by_column"`
	OrderByDirection OrderByDirection          `json:"order_by_direction"`
	Page             int32                     `json:"page"`
	PageSize         int32                     `json:"page_size"`
	Tags             []string                  `json:"tags,omitempty"`
}
