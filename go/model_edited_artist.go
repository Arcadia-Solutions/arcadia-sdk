package arcadia

type EditedArtist struct {
	Aliases       []string `json:"aliases"`
	Description   string   `json:"description"`
	ExternalLinks []string `json:"external_links"`
	Id            int64    `json:"id"`
	Name          string   `json:"name"`
	Pictures      []string `json:"pictures"`
}
