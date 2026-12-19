package arcadia

type GetNotifications200Response struct {
	Data        Notifications `json:"data"`
	SideEffects []SideEffect  `json:"side_effects"`
}
