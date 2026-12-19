package arcadia

// ScrapedExternalData The data returned by an external source plugin. Artists are given by name, arcadia creates them and turns them into affiliated artists.
type ScrapedExternalData struct {
	AffiliatedArtists []ScrapedAffiliatedArtist `json:"affiliated_artists,omitempty"`
	EditionGroup      *UserCreatedEditionGroup  `json:"edition_group,omitempty"`
	// The isbn-10 of a book, converted into the edition group's isbn-13 when the plugin gave none.
	Isbn10 *string `json:"isbn_10,omitempty"`
	// The rating found on the scraped page, saved before the title group is created so it does not have to be asked for again.
	PublicRating *ScrapedPublicRating   `json:"public_rating,omitempty"`
	TitleGroup   *UserCreatedTitleGroup `json:"title_group,omitempty"`
}
