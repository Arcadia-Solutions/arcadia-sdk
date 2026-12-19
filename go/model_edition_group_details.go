package arcadia

// EditionGroupDetails The attributes of an edition group that depend on the content type of its title group
type EditionGroupDetails struct {
	ContentType     EditionGroupDetailsContentType `json:"content_type"`
	CatalogueNumber *string                        `json:"catalogue_number,omitempty"`
	RecordLabel     *string                        `json:"record_label,omitempty"`
	BookFormat      *BookFormat                    `json:"book_format,omitempty"`
	Isbn13          *string                        `json:"isbn_13,omitempty"`
	Location        *string                        `json:"location,omitempty"`
}

type EditionGroupDetailsContentType string

const (
	EditionGroupDetailsContentTypeMovie           EditionGroupDetailsContentType = "movie"
	EditionGroupDetailsContentTypeVideo           EditionGroupDetailsContentType = "video"
	EditionGroupDetailsContentTypeTvShow          EditionGroupDetailsContentType = "tv_show"
	EditionGroupDetailsContentTypeMusic           EditionGroupDetailsContentType = "music"
	EditionGroupDetailsContentTypePodcast         EditionGroupDetailsContentType = "podcast"
	EditionGroupDetailsContentTypeSoftware        EditionGroupDetailsContentType = "software"
	EditionGroupDetailsContentTypeBook            EditionGroupDetailsContentType = "book"
	EditionGroupDetailsContentTypeLivePerformance EditionGroupDetailsContentType = "live_performance"
	EditionGroupDetailsContentTypeCollection      EditionGroupDetailsContentType = "collection"
)
