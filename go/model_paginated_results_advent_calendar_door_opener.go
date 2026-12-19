package arcadia

type PaginatedResultsAdventCalendarDoorOpener struct {
	Page       int32                                                  `json:"page"`
	PageSize   int32                                                  `json:"page_size"`
	Results    []PaginatedResultsAdventCalendarDoorOpenerResultsInner `json:"results"`
	TotalItems int64                                                  `json:"total_items"`
}
