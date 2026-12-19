package arcadia

type CreateTorrentRequestVote200Response struct {
	Data        TorrentRequestVote `json:"data"`
	SideEffects []SideEffect       `json:"side_effects"`
}
