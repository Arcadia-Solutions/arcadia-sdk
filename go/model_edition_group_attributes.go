package arcadia

// EditionGroupAttributes The columns of the attributes that only exist for some content types, as sent by the client
type EditionGroupAttributes struct {
	BookFormat      *BookFormat `json:"book_format,omitempty"`
	CatalogueNumber *string     `json:"catalogue_number,omitempty"`
	Isbn13          *string     `json:"isbn_13,omitempty"`
	Location        *string     `json:"location,omitempty"`
	RecordLabel     *string     `json:"record_label,omitempty"`
}
