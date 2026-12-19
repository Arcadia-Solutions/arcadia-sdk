package arcadia

type TwoFactorAuthenticationCode struct {
	// current code of the TOTP app, or one of the recovery codes
	Code           string `json:"code"`
	IsRecoveryCode bool   `json:"is_recovery_code"`
}
