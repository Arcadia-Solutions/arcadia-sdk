package arcadia

type UserCreatedUserClass struct {
	AutomaticDemotion                         bool             `json:"automatic_demotion"`
	AutomaticPromotion                        bool             `json:"automatic_promotion"`
	MaxSnatchesPerDay                         *int32           `json:"max_snatches_per_day,omitempty"`
	Name                                      string           `json:"name"`
	NewPermissions                            []UserPermission `json:"new_permissions"`
	PreviousUserClass                         *string          `json:"previous_user_class,omitempty"`
	PromotionAllowedWhileWarned               bool             `json:"promotion_allowed_while_warned"`
	PromotionCostBonusPoints                  int64            `json:"promotion_cost_bonus_points"`
	RequiredAccountAgeInDays                  int32            `json:"required_account_age_in_days"`
	RequiredAverageSeedingTimeInHours         int32            `json:"required_average_seeding_time_in_hours"`
	RequiredDownloaded                        int64            `json:"required_downloaded"`
	RequiredForumPosts                        int32            `json:"required_forum_posts"`
	RequiredForumPostsInUniqueThreads         int32            `json:"required_forum_posts_in_unique_threads"`
	RequiredRatio                             float64          `json:"required_ratio"`
	RequiredSeedingSize                       int64            `json:"required_seeding_size"`
	RequiredTitleGroupComments                int32            `json:"required_title_group_comments"`
	RequiredTorrentSnatched                   int32            `json:"required_torrent_snatched"`
	RequiredTorrentUploads                    int32            `json:"required_torrent_uploads"`
	RequiredTorrentUploadsInUniqueTitleGroups int32            `json:"required_torrent_uploads_in_unique_title_groups"`
	RequiredUploaded                          int64            `json:"required_uploaded"`
}
