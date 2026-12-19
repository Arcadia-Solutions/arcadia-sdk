package arcadia

type UserBadgeCriteria struct {
	MinimumTitleGroupAmount         *int64                `json:"minimum_title_group_amount,omitempty"`
	Search                          *TorrentSearch        `json:"search,omitempty"`
	Type                            UserBadgeCriteriaType `json:"type"`
	MinimumPostAmount               *int32                `json:"minimum_post_amount,omitempty"`
	MinimumPostCharacterCount       *int32                `json:"minimum_post_character_count,omitempty"`
	RequiredSubstring               *string               `json:"required_substring,omitempty"`
	MinimumThreadAmount             *int32                `json:"minimum_thread_amount,omitempty"`
	MinimumThreadNameCharacterCount *int32                `json:"minimum_thread_name_character_count,omitempty"`
	CalendarId                      *int32                `json:"calendar_id,omitempty"`
	// only the doors with these names are counted, every door is counted when empty
	DoorNames               []string `json:"door_names,omitempty"`
	MinimumOpenedDoorAmount *int32   `json:"minimum_opened_door_amount,omitempty"`
	MinimumAccountAgeInDays *int32   `json:"minimum_account_age_in_days,omitempty"`
	MaximumRating           *int32   `json:"maximum_rating,omitempty"`
	MinimumRating           *int32   `json:"minimum_rating,omitempty"`
	MinimumRatingAmount     *int64   `json:"minimum_rating_amount,omitempty"`
}

type UserBadgeCriteriaType string

const (
	UserBadgeCriteriaTypeTorrentsUploaded    UserBadgeCriteriaType = "torrents_uploaded"
	UserBadgeCriteriaTypeForumPosts          UserBadgeCriteriaType = "forum_posts"
	UserBadgeCriteriaTypeForumThreads        UserBadgeCriteriaType = "forum_threads"
	UserBadgeCriteriaTypeAdventCalendarDoors UserBadgeCriteriaType = "advent_calendar_doors"
	UserBadgeCriteriaTypeAccountAge          UserBadgeCriteriaType = "account_age"
	UserBadgeCriteriaTypeTitleGroupRatings   UserBadgeCriteriaType = "title_group_ratings"
)
