package arcadia

type AwardUserBadge201Response struct {
	Data        UserEarnedBadge `json:"data"`
	SideEffects []SideEffect    `json:"side_effects"`
}
