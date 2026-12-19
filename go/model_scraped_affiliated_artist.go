package arcadia

// ScrapedAffiliatedArtist An artist as returned by a scraper, before it has been created in the database.
type ScrapedAffiliatedArtist struct {
	Aliases       []string     `json:"aliases"`
	Description   string       `json:"description"`
	ExternalLinks []string     `json:"external_links,omitempty"`
	Name          string       `json:"name"`
	Nickname      *string      `json:"nickname,omitempty"`
	Pictures      []string     `json:"pictures"`
	Roles         []ArtistRole `json:"roles"`
}
