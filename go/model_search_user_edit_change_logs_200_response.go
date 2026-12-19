package arcadia

type SearchUserEditChangeLogs200Response struct {
	Data        PaginatedResultsUserEditChangeLogResult `json:"data"`
	SideEffects []SideEffect                            `json:"side_effects"`
}
