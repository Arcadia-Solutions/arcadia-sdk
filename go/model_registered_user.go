package arcadia

// RegisteredUser Answered to a registration, without the password hash, passkey and other private columns of the user.
type RegisteredUser struct {
	Email string `json:"email"`
	// whether the user has to follow the link sent to their email before logging in
	EmailConfirmationRequired bool   `json:"email_confirmation_required"`
	Id                        int32  `json:"id"`
	Username                  string `json:"username"`
}
