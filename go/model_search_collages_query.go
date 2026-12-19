package arcadia

type SearchCollagesQuery struct {
	Name             *string                    `json:"name,omitempty"`
	OrderByColumn    CollageSearchOrderByColumn `json:"order_by_column"`
	OrderByDirection OrderByDirection           `json:"order_by_direction"`
	Page             int32                      `json:"page"`
	PageSize         int32                      `json:"page_size"`
	Tags             []string                   `json:"tags,omitempty"`
}
