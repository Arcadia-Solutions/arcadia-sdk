package arcadia

type GetNotificationCounts200Response struct {
	Data        NotificationCounts `json:"data"`
	SideEffects []SideEffect       `json:"side_effects"`
}
