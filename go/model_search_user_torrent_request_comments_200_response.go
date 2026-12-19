package arcadia

type SearchUserTorrentRequestComments200Response struct {
	Data        PaginatedResultsTorrentRequestCommentWithLocation `json:"data"`
	SideEffects []SideEffect                                      `json:"side_effects"`
}
