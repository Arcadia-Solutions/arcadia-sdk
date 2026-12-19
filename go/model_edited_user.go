package arcadia

type EditedUser struct {
	Avatar *string `json:"avatar,omitempty"`
	// required to change the email, as it is where account recovery is sent
	CurrentPassword *string `json:"current_password,omitempty"`
	Description     string  `json:"description"`
	Email           string  `json:"email"`
}
