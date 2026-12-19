package arcadia

// CreatedAPIKey An API key right after its creation, the only time its value is known to the user.
type CreatedAPIKey struct {
	ApiKey APIKey `json:"api_key"`
	Value  string `json:"value"`
}
