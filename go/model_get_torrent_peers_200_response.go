package arcadia

type GetTorrentPeers200Response struct {
	Data        []PublicPeer `json:"data"`
	SideEffects []SideEffect `json:"side_effects"`
}
