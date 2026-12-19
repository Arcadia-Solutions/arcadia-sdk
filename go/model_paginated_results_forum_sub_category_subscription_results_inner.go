package arcadia

import "time"

type PaginatedResultsForumSubCategorySubscriptionResultsInner struct {
	Id           int32     `json:"id"`
	Name         string    `json:"name"`
	SubscribedAt time.Time `json:"subscribed_at"`
}
