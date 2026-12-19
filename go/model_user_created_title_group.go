package arcadia

type UserCreatedTitleGroup struct {
	AffiliatedArtists                []UserCreatedAffiliatedArtist `json:"affiliated_artists"`
	Category                         *TitleGroupCategory           `json:"category,omitempty"`
	ContentType                      ContentType                   `json:"content_type"`
	CountryFrom                      *string                       `json:"country_from,omitempty"`
	Covers                           []string                      `json:"covers"`
	Description                      string                        `json:"description"`
	ExternalLinks                    []string                      `json:"external_links"`
	MasterGroupId                    *int32                        `json:"master_group_id,omitempty"`
	Name                             string                        `json:"name"`
	NameAliases                      []string                      `json:"name_aliases"`
	OriginalLanguage                 *Language                     `json:"original_language,omitempty"`
	OriginalReleaseDate              *string                       `json:"original_release_date"`
	OriginalReleaseDateOnlyYearKnown bool                          `json:"original_release_date_only_year_known"`
	Platform                         *Platform                     `json:"platform,omitempty"`
	Screenshots                      []string                      `json:"screenshots"`
	SeriesId                         *int64                        `json:"series_id,omitempty"`
	Tagline                          *string                       `json:"tagline,omitempty"`
	Tags                             []string                      `json:"tags"`
	Trailers                         []string                      `json:"trailers"`
}
