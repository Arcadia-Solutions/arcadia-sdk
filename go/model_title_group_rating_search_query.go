package arcadia

// TitleGroupRatingSearchQuery Query of the paginated ratings of a title group whose rating is within `minimum_rating..=maximum_rating` and whose comment contains `content` (case insensitive, empty matches every rating).
type TitleGroupRatingSearchQuery struct {
	Content          string                              `json:"content"`
	MaximumRating    int32                               `json:"maximum_rating"`
	MinimumRating    int32                               `json:"minimum_rating"`
	OrderByColumn    TitleGroupRatingSearchOrderByColumn `json:"order_by_column"`
	OrderByDirection OrderByDirection                    `json:"order_by_direction"`
	Page             int32                               `json:"page"`
	PageSize         int32                               `json:"page_size"`
	TitleGroupId     int32                               `json:"title_group_id"`
}
