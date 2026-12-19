package arcadia

type CreatePasswordResetToken201Response struct {
	Data        GeneratedPasswordResetToken `json:"data"`
	SideEffects []SideEffect                `json:"side_effects"`
}
