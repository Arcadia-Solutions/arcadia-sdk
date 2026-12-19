package arcadia

type UserResetPassword struct {
	NewPassword       string `json:"new_password"`
	NewPasswordVerify string `json:"new_password_verify"`
	Token             string `json:"token"`
}
