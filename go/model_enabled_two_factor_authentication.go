package arcadia

type EnabledTwoFactorAuthentication struct {
	// single use codes replacing the TOTP app when it is lost, only shown once
	RecoveryCodes []string `json:"recovery_codes"`
	// tokens keeping the current session open, as every other session is closed
	Tokens LoginResponse `json:"tokens"`
}
