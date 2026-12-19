package arcadia

type UserCreatedUserApplication struct {
	Body     string `json:"body"`
	Email    string `json:"email"`
	Referral string `json:"referral"`
}
