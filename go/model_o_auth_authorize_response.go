package arcadia

type OAuthAuthorizeResponse struct {
	// Where to send the browser: the client's redirect URI with a code, or with an error.
	RedirectUrl string `json:"redirect_url"`
}
