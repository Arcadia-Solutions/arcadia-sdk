package arcadia

type Register struct {
	Email          string `json:"email"`
	Password       string `json:"password"`
	PasswordVerify string `json:"password_verify"`
	Username       string `json:"username"`
}
