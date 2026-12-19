package arcadia

type IrcAuthRequest struct {
	AccountName string `json:"accountName"`
	Passphrase  string `json:"passphrase"`
}
