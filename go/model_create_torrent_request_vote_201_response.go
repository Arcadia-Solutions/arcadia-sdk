package arcadia

type CreateTorrentRequestVote201Response struct {
	Data        TorrentRequestVote `json:"data"`
	SideEffects []SideEffect       `json:"side_effects"`
}
