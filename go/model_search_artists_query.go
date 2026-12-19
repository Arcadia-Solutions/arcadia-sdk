package arcadia

type SearchArtistsQuery struct {
	Name             *string                   `json:"name,omitempty"`
	OrderByColumn    ArtistSearchOrderByColumn `json:"order_by_column"`
	OrderByDirection OrderByDirection          `json:"order_by_direction"`
	Page             int32                     `json:"page"`
	PageSize         int32                     `json:"page_size"`
}
