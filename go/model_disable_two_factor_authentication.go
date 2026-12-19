package arcadia

type DisableTwoFactorAuthentication struct {
	Password                string                      `json:"password"`
	TwoFactorAuthentication TwoFactorAuthenticationCode `json:"two_factor_authentication"`
}
