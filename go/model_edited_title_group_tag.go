package arcadia

type EditedTitleGroupTag struct {
	Id       int32    `json:"id"`
	Name     string   `json:"name"`
	Synonyms []string `json:"synonyms"`
}
