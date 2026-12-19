package arcadia

type ArtistLite struct {
	Aliases  []string `json:"aliases"`
	Id       int64    `json:"id"`
	Name     string   `json:"name"`
	Pictures []string `json:"pictures"`
}
