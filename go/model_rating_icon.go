package arcadia

// RatingIcon The icon displayed next to the ratings greater than or equal to `minimum_rating`, up to the next threshold.
type RatingIcon struct {
	IconUrl       string `json:"icon_url"`
	MinimumRating int32  `json:"minimum_rating"`
}
