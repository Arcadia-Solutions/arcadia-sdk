package arcadia

type BonusPointsEndpoint struct {
	Amount      int64      `json:"amount"`
	Method      HttpMethod `json:"method"`
	PathPrefix  string     `json:"path_prefix"`
	Probability int32      `json:"probability"`
}
