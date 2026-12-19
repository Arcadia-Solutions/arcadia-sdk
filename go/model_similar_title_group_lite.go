package arcadia

type SimilarTitleGroupLite struct {
	Cover               *string `json:"cover,omitempty"`
	Id                  int32   `json:"id"`
	Name                string  `json:"name"`
	Note                *string `json:"note,omitempty"`
	OriginalReleaseDate *string `json:"original_release_date"`
}
