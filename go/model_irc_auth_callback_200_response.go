package arcadia

type IRCAuthCallback200Response struct {
	Data        IrcAuthResponse `json:"data"`
	SideEffects []SideEffect    `json:"side_effects"`
}
