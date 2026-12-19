package arcadia

// SiteWideTitleGroupRatingSearchQuery Query of the paginated ratings of every title group, optionally only the ones written by `user_id`, filtered like [`TitleGroupRatingSearchQuery`] (no `content` matches every rating).
type SiteWideTitleGroupRatingSearchQuery struct {
	Content          *string                             `json:"content,omitempty"`
	MaximumRating    int32                               `json:"maximum_rating"`
	MinimumRating    int32                               `json:"minimum_rating"`
	OrderByColumn    TitleGroupRatingSearchOrderByColumn `json:"order_by_column"`
	OrderByDirection OrderByDirection                    `json:"order_by_direction"`
	Page             int32                               `json:"page"`
	PageSize         int32                               `json:"page_size"`
	UserId           *int32                              `json:"user_id,omitempty"`
}
