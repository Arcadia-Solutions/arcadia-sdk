package arcadia

import "time"

type User struct {
	ArtistComments                 int64            `json:"artist_comments"`
	Avatar                         *string          `json:"avatar,omitempty"`
	AverageSeedingTime             int64            `json:"average_seeding_time"`
	Banned                         bool             `json:"banned"`
	BonusPoints                    int64            `json:"bonus_points"`
	ClassLocked                    bool             `json:"class_locked"`
	ClassName                      string           `json:"class_name"`
	CollagesStarted                int64            `json:"collages_started"`
	CreatedAt                      time.Time        `json:"created_at"`
	CssSheetName                   string           `json:"css_sheet_name"`
	CurrentStreak                  int32            `json:"current_streak"`
	CustomTitle                    *string          `json:"custom_title,omitempty"`
	Description                    string           `json:"description"`
	Downloaded                     int64            `json:"downloaded"`
	EditionGroups                  int32            `json:"edition_groups"`
	Email                          string           `json:"email"`
	EmailConfirmed                 bool             `json:"email_confirmed"`
	ForumPosts                     int32            `json:"forum_posts"`
	ForumThreads                   int32            `json:"forum_threads"`
	FreeleechTokens                int32            `json:"freeleech_tokens"`
	HighestStreak                  int32            `json:"highest_streak"`
	Id                             int32            `json:"id"`
	Invitations                    int32            `json:"invitations"`
	Invited                        int64            `json:"invited"`
	IrcPassword                    *string          `json:"irc_password,omitempty"`
	IrcSiteEmbedEnabled            bool             `json:"irc_site_embed_enabled"`
	LastSeen                       time.Time        `json:"last_seen"`
	Leeching                       int32            `json:"leeching"`
	MaxSnatchesPerDay              *int32           `json:"max_snatches_per_day,omitempty"`
	Passkey                        string           `json:"passkey"`
	Permissions                    []UserPermission `json:"permissions"`
	RealDownloaded                 int64            `json:"real_downloaded"`
	RealUploaded                   int64            `json:"real_uploaded"`
	RegisteredFromIp               string           `json:"registered_from_ip"`
	RequestComments                int32            `json:"request_comments"`
	RequestsFilled                 int64            `json:"requests_filled"`
	RequestsVoted                  int64            `json:"requests_voted"`
	Seeding                        int32            `json:"seeding"`
	SeedingSize                    int64            `json:"seeding_size"`
	ShowSlugIcons                  bool             `json:"show_slug_icons"`
	ShowUploadMethod               bool             `json:"show_upload_method"`
	Snatched                       int32            `json:"snatched"`
	TitleGroupComments             int32            `json:"title_group_comments"`
	TitleGroupRatings              int32            `json:"title_group_ratings"`
	TitleGroups                    int32            `json:"title_groups"`
	Torrents                       int32            `json:"torrents"`
	TwoFactorAuthenticationEnabled bool             `json:"two_factor_authentication_enabled"`
	Uploaded                       int64            `json:"uploaded"`
	Username                       string           `json:"username"`
	Warned                         bool             `json:"warned"`
}
