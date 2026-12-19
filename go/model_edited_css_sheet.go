package arcadia

type EditedCssSheet struct {
	Css             string `json:"css"`
	Name            string `json:"name"`
	OldName         string `json:"old_name"`
	PreviewImageUrl string `json:"preview_image_url"`
}
