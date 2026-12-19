package arcadia

type OAuthAuthorize struct {
	// Query string of the authorization request, as the frontend authorize page received it.
	AuthorizationQuery string `json:"authorization_query"`
}
