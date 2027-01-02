package arcadia

import (
	"context"
	"net/http"
)

// ChangeUserClass sends PUT /api/users/{id}/class
func (c *Client) ChangeUserClass(ctx context.Context, id int32, userClassChange UserClassChange) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodPut,
		path:       "/api/users/{id}/class",
		pathParams: []param{{"id", id}},
		body:       userClassChange,
	})
}

// ChangeUserPassword sends PUT /api/users/password
func (c *Client) ChangeUserPassword(ctx context.Context, userChangedPassword UserChangedPassword) (*Login200Response, error) {
	return sendJSON[*Login200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/users/password",
		body:   userChangedPassword,
	})
}

// CheckUserRegistrationIp The result of the check is not stored
func (c *Client) CheckUserRegistrationIp(ctx context.Context, id int32) (*CheckUserRegistrationIp200Response, error) {
	return sendJSON[*CheckUserRegistrationIp200Response](ctx, c, request{
		method:     http.MethodGet,
		path:       "/api/users/{id}/registration-ip/check",
		pathParams: []param{{"id", id}},
	})
}

// CreateAPIKey sends POST /api/users/api-keys
func (c *Client) CreateAPIKey(ctx context.Context, userCreatedAPIKey UserCreatedAPIKey) (*CreateAPIKey201Response, error) {
	return sendJSON[*CreateAPIKey201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/users/api-keys",
		body:   userCreatedAPIKey,
	})
}

// CreateIRCAccount sends POST /api/users/irc
func (c *Client) CreateIRCAccount(ctx context.Context) (*ResetIRCPassword200Response, error) {
	return sendJSON[*ResetIRCPassword200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/users/irc",
	})
}

// CreatePasswordResetToken sends POST /api/users/{id}/password-reset-token
func (c *Client) CreatePasswordResetToken(ctx context.Context, id int32) (*CreatePasswordResetToken201Response, error) {
	return sendJSON[*CreatePasswordResetToken201Response](ctx, c, request{
		method:     http.MethodPost,
		path:       "/api/users/{id}/password-reset-token",
		pathParams: []param{{"id", id}},
	})
}

// CreateTwoFactorAuthenticationSecret Returns a new secret, only saved once confirmed with a code of the TOTP app
func (c *Client) CreateTwoFactorAuthenticationSecret(ctx context.Context) (*CreateTwoFactorAuthenticationSecret200Response, error) {
	return sendJSON[*CreateTwoFactorAuthenticationSecret200Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/users/two-factor-authentication",
	})
}

// CreateUserStaffNote sends POST /api/users/{id}/staff-notes
func (c *Client) CreateUserStaffNote(ctx context.Context, id int32, userCreatedStaffNote UserCreatedStaffNote) (*CreateUserStaffNote201Response, error) {
	return sendJSON[*CreateUserStaffNote201Response](ctx, c, request{
		method:     http.MethodPost,
		path:       "/api/users/{id}/staff-notes",
		pathParams: []param{{"id", id}},
		body:       userCreatedStaffNote,
	})
}

// DeleteAPIKey sends DELETE /api/users/api-keys/{id}
func (c *Client) DeleteAPIKey(ctx context.Context, id int64) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/users/api-keys/{id}",
		pathParams: []param{{"id", id}},
	})
}

// DeleteUserStaffNote sends DELETE /api/users/{id}/staff-notes/{staff_note_id}
func (c *Client) DeleteUserStaffNote(ctx context.Context, id int32, staffNoteId int64) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/users/{id}/staff-notes/{staff_note_id}",
		pathParams: []param{{"id", id}, {"staff_note_id", staffNoteId}},
	})
}

// DisableTwoFactorAuthentication sends DELETE /api/users/two-factor-authentication
func (c *Client) DisableTwoFactorAuthentication(ctx context.Context, disableTwoFactorAuthentication DisableTwoFactorAuthentication) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodDelete,
		path:   "/api/users/two-factor-authentication",
		body:   disableTwoFactorAuthentication,
	})
}

// DisableUserTwoFactorAuthentication sends DELETE /api/users/{id}/two-factor-authentication
func (c *Client) DisableUserTwoFactorAuthentication(ctx context.Context, id int32) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/users/{id}/two-factor-authentication",
		pathParams: []param{{"id", id}},
	})
}

// DownloadUserTorrentsParams holds the query parameters of DownloadUserTorrents
type DownloadUserTorrentsParams struct {
	Type_ UserTorrentsArchiveKind // Which set of the current user's torrents to archive.
}

// DownloadUserTorrents sends GET /api/users/me/torrents-archive
func (c *Client) DownloadUserTorrents(ctx context.Context, params DownloadUserTorrentsParams) (*http.Response, error) {
	return c.send(ctx, request{
		method: http.MethodGet,
		path:   "/api/users/me/torrents-archive",
		query: []param{
			{"type", params.Type_},
		},
	})
}

// EditUser sends PUT /api/users
func (c *Client) EditUser(ctx context.Context, editedUser EditedUser) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPut,
		path:   "/api/users",
		body:   editedUser,
	})
}

// EditUserPermissions sends PUT /api/users/{id}/permissions
func (c *Client) EditUserPermissions(ctx context.Context, id int32, updatedUserPermissions UpdatedUserPermissions) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodPut,
		path:       "/api/users/{id}/permissions",
		pathParams: []param{{"id", id}},
		body:       updatedUserPermissions,
	})
}

// EditUserStaffNote sends PUT /api/users/{id}/staff-notes/{staff_note_id}
func (c *Client) EditUserStaffNote(ctx context.Context, id int32, staffNoteId int64, editedUserStaffNote EditedUserStaffNote) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodPut,
		path:       "/api/users/{id}/staff-notes/{staff_note_id}",
		pathParams: []param{{"id", id}, {"staff_note_id", staffNoteId}},
		body:       editedUserStaffNote,
	})
}

// EnableTwoFactorAuthentication sends PUT /api/users/two-factor-authentication
func (c *Client) EnableTwoFactorAuthentication(ctx context.Context, enableTwoFactorAuthentication EnableTwoFactorAuthentication) (*EnableTwoFactorAuthentication200Response, error) {
	return sendJSON[*EnableTwoFactorAuthentication200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/users/two-factor-authentication",
		body:   enableTwoFactorAuthentication,
	})
}

// GetAPIKeys The API keys of the current user
func (c *Client) GetAPIKeys(ctx context.Context) (*GetAPIKeys200Response, error) {
	return sendJSON[*GetAPIKeys200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/users/api-keys",
	})
}

// GetMe sends GET /api/users/me
func (c *Client) GetMe(ctx context.Context) (*GetMe200Response, error) {
	return sendJSON[*GetMe200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/users/me",
	})
}

// GetTorrentActivitiesOverviewParams holds the query parameters of GetTorrentActivitiesOverview
type GetTorrentActivitiesOverviewParams struct {
	HoursSeedingPerDay int32
	SeedersPerTorrent  SeedersPerTorrent
}

// GetTorrentActivitiesOverview sends GET /api/users/torrent-activities/overview
func (c *Client) GetTorrentActivitiesOverview(ctx context.Context, params GetTorrentActivitiesOverviewParams) (*GetTorrentActivitiesOverview200Response, error) {
	return sendJSON[*GetTorrentActivitiesOverview200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/users/torrent-activities/overview",
		query: []param{
			{"hours_seeding_per_day", params.HoursSeedingPerDay},
			{"seeders_per_torrent", params.SeedersPerTorrent},
		},
	})
}

// GetUserParams holds the query parameters of GetUser
type GetUserParams struct {
	Id int32
}

// GetUser sends GET /api/users
func (c *Client) GetUser(ctx context.Context, params GetUserParams) (*GetUser200Response, error) {
	return sendJSON[*GetUser200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/users",
		query: []param{
			{"id", params.Id},
		},
	})
}

// GetUserPermissions sends GET /api/users/{id}/permissions
func (c *Client) GetUserPermissions(ctx context.Context, id int32) (*GetUserPermissions200Response, error) {
	return sendJSON[*GetUserPermissions200Response](ctx, c, request{
		method:     http.MethodGet,
		path:       "/api/users/{id}/permissions",
		pathParams: []param{{"id", id}},
	})
}

// GetUserRegistrationIp The registration ip of the user and its stored check
func (c *Client) GetUserRegistrationIp(ctx context.Context, id int32) (*GetUserRegistrationIp200Response, error) {
	return sendJSON[*GetUserRegistrationIp200Response](ctx, c, request{
		method:     http.MethodGet,
		path:       "/api/users/{id}/registration-ip",
		pathParams: []param{{"id", id}},
	})
}

// GetUserSettings sends GET /api/users/settings
func (c *Client) GetUserSettings(ctx context.Context) (*GetUserSettings200Response, error) {
	return sendJSON[*GetUserSettings200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/users/settings",
	})
}

// GetUserStaffNotes sends GET /api/users/{id}/staff-notes
func (c *Client) GetUserStaffNotes(ctx context.Context, id int32) (*GetUserStaffNotes200Response, error) {
	return sendJSON[*GetUserStaffNotes200Response](ctx, c, request{
		method:     http.MethodGet,
		path:       "/api/users/{id}/staff-notes",
		pathParams: []param{{"id", id}},
	})
}

// GetUserTorrentActivitiesParams holds the query parameters of GetUserTorrentActivities
type GetUserTorrentActivitiesParams struct {
	Page                    int32
	PageSize                int32
	IncludeUnseededTorrents bool
	OrderByColumn           TorrentActivityOrderByColumn
	OrderByDirection        OrderByDirection
	HoursSeedingPerDay      int32
	SeedersPerTorrent       SeedersPerTorrent
}

// GetUserTorrentActivities sends GET /api/users/torrent-activities
func (c *Client) GetUserTorrentActivities(ctx context.Context, params GetUserTorrentActivitiesParams) (*GetUserTorrentActivities200Response, error) {
	return sendJSON[*GetUserTorrentActivities200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/users/torrent-activities",
		query: []param{
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"include_unseeded_torrents", params.IncludeUnseededTorrents},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
			{"hours_seeding_per_day", params.HoursSeedingPerDay},
			{"seeders_per_torrent", params.SeedersPerTorrent},
		},
	})
}

// LockUserClass sends PUT /api/users/{id}/lock-class
func (c *Client) LockUserClass(ctx context.Context, id int32, userClassLockStatus UserClassLockStatus) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodPut,
		path:       "/api/users/{id}/lock-class",
		pathParams: []param{{"id", id}},
		body:       userClassLockStatus,
	})
}

// RemoveUserWarnings sends DELETE /api/users/{id}/warnings
func (c *Client) RemoveUserWarnings(ctx context.Context, id int32) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodDelete,
		path:       "/api/users/{id}/warnings",
		pathParams: []param{{"id", id}},
	})
}

// ResetIRCPassword sends PUT /api/users/irc
func (c *Client) ResetIRCPassword(ctx context.Context) (*ResetIRCPassword200Response, error) {
	return sendJSON[*ResetIRCPassword200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/users/irc",
	})
}

// ResetPasskey sends PUT /api/users/passkey
func (c *Client) ResetPasskey(ctx context.Context) (*ResetPasskey200Response, error) {
	return sendJSON[*ResetPasskey200Response](ctx, c, request{
		method: http.MethodPut,
		path:   "/api/users/passkey",
	})
}

// SearchBonusPointsLogsParams holds the query parameters of SearchBonusPointsLogs
type SearchBonusPointsLogsParams struct {
	Page             int32
	PageSize         int32
	OrderByColumn    BonusPointsLogOrderByColumn
	OrderByDirection OrderByDirection
	FromDate         string
	ToDate           string
	Actions          string
	UserId           int32 // user whose logs are searched. searching the logs of another user requires the see_foreign_bonus_points_logs permission
}

// SearchBonusPointsLogs sends GET /api/users/bonus-points-logs
func (c *Client) SearchBonusPointsLogs(ctx context.Context, params SearchBonusPointsLogsParams) (*SearchBonusPointsLogs200Response, error) {
	return sendJSON[*SearchBonusPointsLogs200Response](ctx, c, request{
		method: http.MethodGet,
		path:   "/api/users/bonus-points-logs",
		query: []param{
			{"page", params.Page},
			{"page_size", params.PageSize},
			{"order_by_column", params.OrderByColumn},
			{"order_by_direction", params.OrderByDirection},
			{"from_date", params.FromDate},
			{"to_date", params.ToDate},
			{"actions", params.Actions},
			{"user_id", params.UserId},
		},
	})
}

// SendEmailConfirmationLink sends POST /api/users/email-confirmation
func (c *Client) SendEmailConfirmationLink(ctx context.Context) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPost,
		path:   "/api/users/email-confirmation",
	})
}

// SetUserCustomTitle sends PUT /api/users/{id}/custom-title
func (c *Client) SetUserCustomTitle(ctx context.Context, id int32, updateUserCustomTitle UpdateUserCustomTitle) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodPut,
		path:       "/api/users/{id}/custom-title",
		pathParams: []param{{"id", id}},
		body:       updateUserCustomTitle,
	})
}

// SetUserRegistrationIpCheck sends PUT /api/users/{id}/registration-ip
func (c *Client) SetUserRegistrationIpCheck(ctx context.Context, id int32, ipCheck IpCheck) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodPut,
		path:       "/api/users/{id}/registration-ip",
		pathParams: []param{{"id", id}},
		body:       ipCheck,
	})
}

// StaffEditUser sends PUT /api/users/{id}/profile
func (c *Client) StaffEditUser(ctx context.Context, id int32, editedUser EditedUser) error {
	return c.sendNoContent(ctx, request{
		method:     http.MethodPut,
		path:       "/api/users/{id}/profile",
		pathParams: []param{{"id", id}},
		body:       editedUser,
	})
}

// UpdateUploadedTorrentsAnonymity sends PUT /api/users/uploaded-torrents-anonymity
func (c *Client) UpdateUploadedTorrentsAnonymity(ctx context.Context, updateUploadedTorrentsAnonymity UpdateUploadedTorrentsAnonymity) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPut,
		path:   "/api/users/uploaded-torrents-anonymity",
		body:   updateUploadedTorrentsAnonymity,
	})
}

// UpdateUserSettings sends PUT /api/users/settings
func (c *Client) UpdateUserSettings(ctx context.Context, userSettings UserSettings) error {
	return c.sendNoContent(ctx, request{
		method: http.MethodPut,
		path:   "/api/users/settings",
		body:   userSettings,
	})
}

// WarnUser sends POST /api/users/warn
func (c *Client) WarnUser(ctx context.Context, userCreatedUserWarning UserCreatedUserWarning) (*WarnUser201Response, error) {
	return sendJSON[*WarnUser201Response](ctx, c, request{
		method: http.MethodPost,
		path:   "/api/users/warn",
		body:   userCreatedUserWarning,
	})
}
