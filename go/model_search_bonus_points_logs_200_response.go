package arcadia

type SearchBonusPointsLogs200Response struct {
	Data        PaginatedResultsBonusPointsLog `json:"data"`
	SideEffects []SideEffect                   `json:"side_effects"`
}
