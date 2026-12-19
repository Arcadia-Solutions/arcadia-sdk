package arcadia

import "time"

type CollageSubscription struct {
	Cover        *string   `json:"cover,omitempty"`
	Id           int64     `json:"id"`
	Name         string    `json:"name"`
	SubscribedAt time.Time `json:"subscribed_at"`
}
