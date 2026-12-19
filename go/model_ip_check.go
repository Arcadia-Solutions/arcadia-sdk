package arcadia

type IpCheck struct {
	// Name of the provider in the configuration.
	Provider string        `json:"provider"`
	Result   IpCheckResult `json:"result"`
}
