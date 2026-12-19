package arcadia

import "time"

type TitleGroup struct {
	Category                         *TitleGroupCategory `json:"category,omitempty"`
	ContentType                      ContentType         `json:"content_type"`
	CountryFrom                      *string             `json:"country_from,omitempty"`
	Covers                           []string            `json:"covers"`
	CreatedAt                        time.Time           `json:"created_at"`
	CreatedById                      int32               `json:"created_by_id"`
	Description                      string              `json:"description"`
	ExternalLinks                    []string            `json:"external_links"`
	Id                               int32               `json:"id"`
	MasterGroupId                    *int32              `json:"master_group_id,omitempty"`
	Name                             string              `json:"name"`
	NameAliases                      []string            `json:"name_aliases"`
	OriginalLanguage                 *Language           `json:"original_language,omitempty"`
	OriginalReleaseDate              *string             `json:"original_release_date"`
	OriginalReleaseDateOnlyYearKnown bool                `json:"original_release_date_only_year_known"`
	Platform                         *Platform           `json:"platform,omitempty"`
	// the collected ratings of the title group on external websites
	PublicRatings []PublicRating `json:"public_ratings"`
	Screenshots   []string       `json:"screenshots"`
	SeriesId      *int64         `json:"series_id,omitempty"`
	Tagline       *string        `json:"tagline,omitempty"`
	Tags          []string       `json:"tags"`
	Trailers      []string       `json:"trailers"`
	UpdatedAt     time.Time      `json:"updated_at"`
	// mean of the ratings of the title group, None when there is none
	UserRatingAverage *float32 `json:"user_rating_average,omitempty"`
	UserRatingCount   int32    `json:"user_rating_count"`
}
