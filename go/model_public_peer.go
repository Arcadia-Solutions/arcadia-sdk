package arcadia

type PublicPeer struct {
	Agent      string   `json:"agent"`
	Downloaded int64    `json:"downloaded"`
	Ip         *string  `json:"ip,omitempty"`
	Left       int64    `json:"left"`
	Port       *int32   `json:"port,omitempty"`
	Seeder     bool     `json:"seeder"`
	Uploaded   int64    `json:"uploaded"`
	User       UserLite `json:"user"`
}
