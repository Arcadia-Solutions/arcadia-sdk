package arcadia

type MasterGroupEntry struct {
	ContentType ContentType `json:"content_type"`
	Id          int32       `json:"id"`
	Name        string      `json:"name"`
	Platform    *Platform   `json:"platform,omitempty"`
}
