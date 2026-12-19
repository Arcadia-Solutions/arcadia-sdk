package arcadia

type UserCreatedEditionGroup struct {
	BookFormat               *BookFormat `json:"book_format,omitempty"`
	CatalogueNumber          *string     `json:"catalogue_number,omitempty"`
	Isbn13                   *string     `json:"isbn_13,omitempty"`
	Location                 *string     `json:"location,omitempty"`
	RecordLabel              *string     `json:"record_label,omitempty"`
	Covers                   []string    `json:"covers"`
	Description              *string     `json:"description,omitempty"`
	Distributor              *string     `json:"distributor,omitempty"`
	ExternalLinks            []string    `json:"external_links"`
	Name                     *string     `json:"name,omitempty"`
	ReleaseDate              *string     `json:"release_date"`
	ReleaseDateOnlyYearKnown bool        `json:"release_date_only_year_known"`
	Source                   *Source     `json:"source,omitempty"`
	TitleGroupId             int32       `json:"title_group_id"`
}
