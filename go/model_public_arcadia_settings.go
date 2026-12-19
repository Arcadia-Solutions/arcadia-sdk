package arcadia

type PublicArcadiaSettings struct {
	AvailableShopItems          []AvailableShopItem    `json:"available_shop_items"`
	BonusPointsAlias            string                 `json:"bonus_points_alias"`
	BonusPointsDecimalPlaces    int32                  `json:"bonus_points_decimal_places"`
	CustomFooter                *string                `json:"custom_footer,omitempty"`
	CustomJsCode                *string                `json:"custom_js_code,omitempty"`
	DisplayImageHostDragAndDrop bool                   `json:"display_image_host_drag_and_drop"`
	DisplayableUserStats        []DisplayableUserStats `json:"displayable_user_stats"`
	DisplayedTopBarStats        []DisplayedTopBarStats `json:"displayed_top_bar_stats"`
	EmailsEnabled               bool                   `json:"emails_enabled"`
	GlobalDownloadFactor        int32                  `json:"global_download_factor"`
	GlobalUploadFactor          int32                  `json:"global_upload_factor"`
	IrcEnabled                  bool                   `json:"irc_enabled"`
	IrcWebchatDefaultChannels   []string               `json:"irc_webchat_default_channels"`
	IrcWebchatEnabled           bool                   `json:"irc_webchat_enabled"`
	LogoSubtitle                *string                `json:"logo_subtitle,omitempty"`
	MinAmountTagsTitleGroup     int32                  `json:"min_amount_tags_title_group"`
	OpenSignups                 bool                   `json:"open_signups"`
	RatingIcons                 []RatingIcon           `json:"rating_icons"`
	ReseedRequestableAfterHours int32                  `json:"reseed_requestable_after_hours"`
	// set when an advent calendar is published and currently running
	RunningAdventCalendarButtonText *string                      `json:"running_advent_calendar_button_text,omitempty"`
	TorrentRequestVoteCurrencies    []TorrentRequestVoteCurrency `json:"torrent_request_vote_currencies"`
	TwoFactorAuthenticationRequired bool                         `json:"two_factor_authentication_required"`
	UploadsDisabled                 bool                         `json:"uploads_disabled"`
	UploadsDisabledMessage          *string                      `json:"uploads_disabled_message,omitempty"`
	UserRatingLabel                 string                       `json:"user_rating_label"`
}
