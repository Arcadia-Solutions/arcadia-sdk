package arcadia

type TopArtist struct {
	Id      int64   `json:"id"`
	Name    string  `json:"name"`
	Picture *string `json:"picture,omitempty"`
	// in the period of the top
	Snatches int64 `json:"snatches"`
}
