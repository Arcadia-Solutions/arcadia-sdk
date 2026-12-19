package arcadia

type UserCreatedAPIKey struct {
	Name   string        `json:"name"`
	Scopes []APIKeyScope `json:"scopes"`
}
