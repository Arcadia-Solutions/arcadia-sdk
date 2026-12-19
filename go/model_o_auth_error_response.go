package arcadia

// OAuthErrorResponse An OAuth2 error answer, shaped as `{error}`.
type OAuthErrorResponse struct {
	Error string `json:"error"`
}
