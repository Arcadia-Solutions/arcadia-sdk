package arcadia

type UserCreatedSeries struct {
	Banners     []string `json:"banners"`
	Covers      []string `json:"covers"`
	Description string   `json:"description"`
	Name        string   `json:"name"`
	Tags        []string `json:"tags"`
}
