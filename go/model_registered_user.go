package arcadia

// RegisteredUser Answered to a registration, without the password hash, passkey and other private columns of the user.
type RegisteredUser struct {
	Email    string `json:"email"`
	Id       int32  `json:"id"`
	Username string `json:"username"`
}
