package arcadia

type SideEffect struct {
	Amount  *int64         `json:"amount,omitempty"`
	Type    SideEffectType `json:"type"`
	Message *string        `json:"message,omitempty"`
}

type SideEffectType string

const (
	SideEffectTypeBonusPoints   SideEffectType = "bonus_points"
	SideEffectTypeCustomMessage SideEffectType = "custom_message"
)
