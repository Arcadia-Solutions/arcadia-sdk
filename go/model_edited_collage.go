package arcadia

type EditedCollage struct {
	Category    CollageCategory `json:"category"`
	Cover       *string         `json:"cover,omitempty"`
	Description string          `json:"description"`
	Id          int64           `json:"id"`
	Name        string          `json:"name"`
	Tags        []string        `json:"tags"`
}
