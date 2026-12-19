package arcadia

type UserApplicationStatus string

const (
	UserApplicationStatusPending  UserApplicationStatus = "pending"
	UserApplicationStatusAccepted UserApplicationStatus = "accepted"
	UserApplicationStatusRejected UserApplicationStatus = "rejected"
)
