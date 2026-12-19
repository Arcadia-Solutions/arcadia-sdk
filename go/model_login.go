package arcadia

type Login struct {
	Password   string `json:"password"`
	RememberMe bool   `json:"remember_me"`
	// Required when the user enabled two factor authentication, ignored otherwise
	TwoFactorAuthentication *TwoFactorAuthenticationCode `json:"two_factor_authentication,omitempty"`
	Username                string                       `json:"username"`
}
