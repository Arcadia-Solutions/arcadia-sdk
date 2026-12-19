package arcadia

type EditedSeries struct {
	Banners     []string `json:"banners"`
	Covers      []string `json:"covers"`
	Description string   `json:"description"`
	Id          int64    `json:"id"`
	Name        string   `json:"name"`
	Tags        []string `json:"tags"`
}
