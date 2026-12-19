package arcadia

// LogDeduction A deduction of a rip log score, `points` being the amount removed
type LogDeduction struct {
	Points int32  `json:"points"`
	Reason string `json:"reason"`
}
