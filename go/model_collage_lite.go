package arcadia

type CollageLite struct {
	Cover *string `json:"cover,omitempty"`
	Id    int64   `json:"id"`
	Name  string  `json:"name"`
}
