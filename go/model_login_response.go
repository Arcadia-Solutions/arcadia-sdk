package arcadia

type LoginResponse struct {
	RefreshToken string `json:"refresh_token"`
	Token        string `json:"token"`
}
