package arcadia

type SearchUnauthorizedAccessLogs200Response struct {
	Data        PaginatedResultsUnauthorizedAccess `json:"data"`
	SideEffects []SideEffect                       `json:"side_effects"`
}
