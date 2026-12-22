package arcadia

type ArcadiaSettings struct {
	AllowUploaderSetTorrentBonusPointsCost   bool     `json:"allow_uploader_set_torrent_bonus_points_cost"`
	ApprovedImageHosts                       []string `json:"approved_image_hosts"`
	AutomatedMessageOnSignup                 *string  `json:"automated_message_on_signup,omitempty"`
	AutomatedMessageOnSignupConversationName *string  `json:"automated_message_on_signup_conversation_name,omitempty"`
	AutomatedMessageOnSignupLocked           *bool    `json:"automated_message_on_signup_locked,omitempty"`
	AutomatedMessageOnSignupSenderId         *int32   `json:"automated_message_on_signup_sender_id,omitempty"`
	// Appended to the message automatically sent to an uploader when their torrent is marked as trumpable after upload. Leave empty to send the notification without it.
	AutomatedMessageOnTorrentMarkedTrumpable *string               `json:"automated_message_on_torrent_marked_trumpable,omitempty"`
	AvailableShopItems                       []AvailableShopItem   `json:"available_shop_items"`
	BonusPointsAlias                         string                `json:"bonus_points_alias"`
	BonusPointsDecimalPlaces                 int32                 `json:"bonus_points_decimal_places"`
	BonusPointsGivenOnUpload                 int64                 `json:"bonus_points_given_on_upload"`
	BonusPointsPerEndpoint                   []BonusPointsEndpoint `json:"bonus_points_per_endpoint"`
	// When disabled, a user who already has activity on a torrent is never charged its bonus points snatch cost again when snatching it anew.
	ChargeBonusPointsOnResnatch              bool                   `json:"charge_bonus_points_on_resnatch"`
	CustomFooter                             *string                `json:"custom_footer,omitempty"`
	CustomJsCode                             *string                `json:"custom_js_code,omitempty"`
	DefaultCssSheetName                      string                 `json:"default_css_sheet_name"`
	DefaultTorrentBonusPointsCost            int64                  `json:"default_torrent_bonus_points_cost"`
	DefaultUserBonusPointsOnRegistration     int64                  `json:"default_user_bonus_points_on_registration"`
	DefaultUserDownloadedOnRegistration      int64                  `json:"default_user_downloaded_on_registration"`
	DefaultUserFreeleechTokensOnRegistration int32                  `json:"default_user_freeleech_tokens_on_registration"`
	DefaultUserUploadedOnRegistration        int64                  `json:"default_user_uploaded_on_registration"`
	DisplayImageHostDragAndDrop              bool                   `json:"display_image_host_drag_and_drop"`
	DisplayableUserStats                     []DisplayableUserStats `json:"displayable_user_stats"`
	DisplayedTopBarStats                     []DisplayedTopBarStats `json:"displayed_top_bar_stats"`
	GlobalDownloadFactor                     int32                  `json:"global_download_factor"`
	// Site-wide factor (percentage, 100 = unchanged) applied to the bonus points a snatcher is charged when snatching a torrent.
	GlobalSnatchBonusPointsCostFactor int32 `json:"global_snatch_bonus_points_cost_factor"`
	// Site-wide factor (percentage, 100 = unchanged) applied to the bonus points the uploader or current seeders receive when a torrent is snatched.
	GlobalSnatchBonusPointsRewardFactor int32 `json:"global_snatch_bonus_points_reward_factor"`
	GlobalUploadFactor                  int32 `json:"global_upload_factor"`
	// How long after the notification a pending hit and run is confirmed, unless the user seeds the torrent again.
	HitAndRunConfirmationAfterHours int32 `json:"hit_and_run_confirmation_after_hours"`
	// How long a user can stop seeding a torrent before reaching the seed time requirement, until they are notified of a pending hit and run.
	HitAndRunNotificationAfterHours int32 `json:"hit_and_run_notification_after_hours"`
	HitAndRunWarningDurationDays    int32 `json:"hit_and_run_warning_duration_days"`
	// Sent to the users warned for their hit and runs, required when there is a threshold.
	HitAndRunWarningMessage *string `json:"hit_and_run_warning_message,omitempty"`
	// Amount of confirmed hit and runs at which a user is warned, each one only counts towards a single warning. Leave empty to never warn.
	HitAndRunWarningThreshold   *int32       `json:"hit_and_run_warning_threshold,omitempty"`
	InactiveUserBanAfterDays    *int32       `json:"inactive_user_ban_after_days,omitempty"`
	InvitationExpirationDays    int32        `json:"invitation_expiration_days"`
	IrcWebchatDefaultChannels   []string     `json:"irc_webchat_default_channels"`
	IrcWebchatEnabled           bool         `json:"irc_webchat_enabled"`
	LogoSubtitle                *string      `json:"logo_subtitle,omitempty"`
	MinAmountTagsTitleGroup     int32        `json:"min_amount_tags_title_group"`
	OpenSignups                 bool         `json:"open_signups"`
	RatingIcons                 []RatingIcon `json:"rating_icons"`
	ReseedRequestableAfterHours int32        `json:"reseed_requestable_after_hours"`
	// When enabled, a torrent seeded from several clients by the same user is rewarded once per client instead of once per torrent.
	RewardBonusPointsPerSeedingClient bool `json:"reward_bonus_points_per_seeding_client"`
	// How long a snatched torrent must be seeded. Leave empty to disable the hit and runs.
	SeedTimeRequirementHours                *int32                                   `json:"seed_time_requirement_hours,omitempty"`
	ShopFreeleechTokenBasePrice             int64                                    `json:"shop_freeleech_token_base_price"`
	ShopFreeleechTokenDiscountTiers         []FreeleechTokenDiscountTier             `json:"shop_freeleech_token_discount_tiers"`
	ShopUploadBasePricePerGb                int64                                    `json:"shop_upload_base_price_per_gb"`
	ShopUploadDiscountTiers                 []UploadDiscountTier                     `json:"shop_upload_discount_tiers"`
	SnatchedTorrentBonusPointsTransferredTo *SnatchedTorrentBonusPointsTransferredTo `json:"snatched_torrent_bonus_points_transferred_to,omitempty"`
	// When enabled, a user can only rate a title group after snatching or seeding one of its torrents.
	TitleGroupRatingRequiresSnatchOrSeeding bool                         `json:"title_group_rating_requires_snatch_or_seeding"`
	TorrentBonusPointsCostMax               int64                        `json:"torrent_bonus_points_cost_max"`
	TorrentBonusPointsCostMin               int64                        `json:"torrent_bonus_points_cost_min"`
	TorrentMaxReleaseDateAllowed            *string                      `json:"torrent_max_release_date_allowed,omitempty"`
	TorrentRequestVoteCurrencies            []TorrentRequestVoteCurrency `json:"torrent_request_vote_currencies"`
	// When enabled, users without two factor authentication are sent to its setup page until they enable it, and cannot disable it anymore.
	TwoFactorAuthenticationRequired bool    `json:"two_factor_authentication_required"`
	UploadPageTopText               *string `json:"upload_page_top_text,omitempty"`
	// When enabled, creating new title groups, edition groups and torrents is rejected.
	UploadsDisabled bool `json:"uploads_disabled"`
	// Shown on the upload page while uploads are disabled. Leave empty to show a generic notice.
	UploadsDisabledMessage *string `json:"uploads_disabled_message,omitempty"`
	UserClassNameOnSignup  string  `json:"user_class_name_on_signup"`
	// Shown before the user rating of a title group in the torrent search, e.g. \"ACV: 47%\".
	UserRatingLabel string `json:"user_rating_label"`
}
