package arcadia

type SideEffect struct {
	Amount int64          `json:"amount"`
	Type   SideEffectType `json:"type"`
}

type SideEffectType string

const (
	SideEffectTypeBonusPoints SideEffectType = "bonus_points"
)
