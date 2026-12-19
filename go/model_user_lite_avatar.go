package arcadia

type UserLiteAvatar struct {
	Avatar      *string `json:"avatar,omitempty"`
	Banned      bool    `json:"banned"`
	ClassName   string  `json:"class_name"`
	CustomTitle *string `json:"custom_title,omitempty"`
	Id          int32   `json:"id"`
	Username    string  `json:"username"`
	Warned      bool    `json:"warned"`
}
