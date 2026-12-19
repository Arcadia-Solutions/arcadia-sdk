package arcadia

type SearchSubscriptionsQuery struct {
	OrderByColumn    SubscriptionOrderByColumn `json:"order_by_column"`
	OrderByDirection OrderByDirection          `json:"order_by_direction"`
	Page             int32                     `json:"page"`
	PageSize         int32                     `json:"page_size"`
}
