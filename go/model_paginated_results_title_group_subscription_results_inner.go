package arcadia

import "time"

type PaginatedResultsTitleGroupSubscriptionResultsInner struct {
	AffiliatedArtists                []AffiliatedArtistLite      `json:"affiliated_artists"`
	Category                         *TitleGroupCategory         `json:"category,omitempty"`
	ContentType                      ContentType                 `json:"content_type"`
	Covers                           []string                    `json:"covers"`
	EditionGroups                    []EditionGroupHierarchyLite `json:"edition_groups"`
	Id                               int32                       `json:"id"`
	Name                             string                      `json:"name"`
	OriginalReleaseDate              *string                     `json:"original_release_date"`
	OriginalReleaseDateOnlyYearKnown bool                        `json:"original_release_date_only_year_known"`
	Platform                         *Platform                   `json:"platform,omitempty"`
	// the collected ratings of the title group on external websites
	PublicRatings     []PublicRating `json:"public_ratings"`
	Series            *SeriesLite    `json:"series,omitempty"`
	Tags              []string       `json:"tags"`
	UserRatingAverage *float32       `json:"user_rating_average,omitempty"`
	UserRatingCount   int32          `json:"user_rating_count"`
	SubscribedAt      time.Time      `json:"subscribed_at"`
}
