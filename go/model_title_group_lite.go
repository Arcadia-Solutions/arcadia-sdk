package arcadia

type TitleGroupLite struct {
	ContentType                      ContentType            `json:"content_type"`
	Covers                           []string               `json:"covers"`
	EditionGroups                    []EditionGroupInfoLite `json:"edition_groups"`
	Id                               int32                  `json:"id"`
	Name                             string                 `json:"name"`
	OriginalReleaseDate              *string                `json:"original_release_date"`
	OriginalReleaseDateOnlyYearKnown bool                   `json:"original_release_date_only_year_known"`
	Platform                         *Platform              `json:"platform,omitempty"`
	Series                           *SeriesLite            `json:"series,omitempty"`
}
