package arcadia

type ExternalSource struct {
	Id          string `json:"id"`
	Placeholder string `json:"placeholder"`
	// The websites the source accepts links from, each with the content types it supports. The interface shows the input for any content type supported by at least one of them, and lists them next to it once the source holds more than one.
	Sources map[string][]ContentType `json:"sources"`
}
