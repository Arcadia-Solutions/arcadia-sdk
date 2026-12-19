package arcadia

type TwoFactorAuthenticationSecret struct {
	// otpauth URL of the secret, shown as a QR code for the TOTP apps to scan
	OtpauthUrl string `json:"otpauth_url"`
	// base32 secret, for the TOTP apps that cannot scan the QR code
	Secret string `json:"secret"`
}
