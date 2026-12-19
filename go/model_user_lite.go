package arcadia

type UserLite struct {
	Banned   bool   `json:"banned"`
	Id       int32  `json:"id"`
	Username string `json:"username"`
	Warned   bool   `json:"warned"`
}
