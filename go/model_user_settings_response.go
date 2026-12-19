package arcadia

// UserSettingsResponse The settings of a user, with the additional information that is only read, never written with the settings.
type UserSettingsResponse struct {
	CssSheetName        string                 `json:"css_sheet_name"`
	IrcSiteEmbedEnabled bool                   `json:"irc_site_embed_enabled"`
	ParanoiaHiddenLists []HideableUserList     `json:"paranoia_hidden_lists"`
	ParanoiaHiddenStats []DisplayableUserStats `json:"paranoia_hidden_stats"`
	ShowSlugIcons       bool                   `json:"show_slug_icons"`
	ShowUploadMethod    bool                   `json:"show_upload_method"`
	// Amount of torrents the user uploaded anonymously. The anonymity of the uploaded torrents is changed with the dedicated endpoint.
	AnonymousUploadedTorrents int64 `json:"anonymous_uploaded_torrents"`
	// Amount of torrents the user uploaded without being anonymous.
	NonAnonymousUploadedTorrents int64 `json:"non_anonymous_uploaded_torrents"`
}
