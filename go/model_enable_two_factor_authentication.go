package arcadia

type EnableTwoFactorAuthentication struct {
	// current code of the TOTP app, proving it was set up with the secret
	Code string `json:"code"`
	// secret returned by the creation endpoint
	Secret string `json:"secret"`
}
