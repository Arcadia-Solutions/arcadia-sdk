package arcadia

// SubscriptionOrderByColumn `name` is the name or title of the subscribed item
type SubscriptionOrderByColumn string

const (
	SubscriptionOrderByColumnName         SubscriptionOrderByColumn = "name"
	SubscriptionOrderByColumnSubscribedAt SubscriptionOrderByColumn = "subscribed_at"
)
