package arcadia

type UserCreatedCollage struct {
	Category    CollageCategory `json:"category"`
	Cover       *string         `json:"cover,omitempty"`
	Description string          `json:"description"`
	Name        string          `json:"name"`
	Tags        []string        `json:"tags"`
}
