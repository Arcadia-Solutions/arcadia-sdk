package arcadia

type UserSettings struct {
	CssSheetName        string                 `json:"css_sheet_name"`
	IrcSiteEmbedEnabled bool                   `json:"irc_site_embed_enabled"`
	ParanoiaHiddenLists []HideableUserList     `json:"paranoia_hidden_lists"`
	ParanoiaHiddenStats []DisplayableUserStats `json:"paranoia_hidden_stats"`
	ShowSlugIcons       bool                   `json:"show_slug_icons"`
	ShowUploadMethod    bool                   `json:"show_upload_method"`
}
