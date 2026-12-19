package arcadia

type UserCreatedArtist struct {
	Aliases       []string `json:"aliases"`
	Description   string   `json:"description"`
	ExternalLinks []string `json:"external_links"`
	Name          string   `json:"name"`
	Pictures      []string `json:"pictures"`
}
