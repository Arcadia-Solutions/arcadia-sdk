package arcadia

type UserChangedPassword struct {
	CurrentPassword   string `json:"current_password"`
	NewPassword       string `json:"new_password"`
	NewPasswordVerify string `json:"new_password_verify"`
}
