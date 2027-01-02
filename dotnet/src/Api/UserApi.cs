namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task ChangeUserClassAsync(int id, UserClassChange userClassChange, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/users/{id}/class")
        {
            PathParameters = [("id", id)],
            Body = userClassChange,
        }, cancellationToken);

    public Task<Login200Response> ChangeUserPasswordAsync(UserChangedPassword userChangedPassword, CancellationToken cancellationToken = default) =>
        SendJsonAsync<Login200Response>(new("PUT", "/api/users/password")
        {
            Body = userChangedPassword,
        }, cancellationToken);

    /// <summary>The result of the check is not stored</summary>
    public Task<CheckUserRegistrationIp200Response> CheckUserRegistrationIpAsync(int id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CheckUserRegistrationIp200Response>(new("GET", "/api/users/{id}/registration-ip/check")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<CreateAPIKey201Response> CreateAPIKeyAsync(UserCreatedAPIKey userCreatedAPIKey, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateAPIKey201Response>(new("POST", "/api/users/api-keys")
        {
            Body = userCreatedAPIKey,
        }, cancellationToken);

    public Task<ResetIRCPassword200Response> CreateIRCAccountAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<ResetIRCPassword200Response>(new("POST", "/api/users/irc"), cancellationToken);

    public Task<CreatePasswordResetToken201Response> CreatePasswordResetTokenAsync(int id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreatePasswordResetToken201Response>(new("POST", "/api/users/{id}/password-reset-token")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    /// <summary>Returns a new secret, only saved once confirmed with a code of the TOTP app</summary>
    public Task<CreateTwoFactorAuthenticationSecret200Response> CreateTwoFactorAuthenticationSecretAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateTwoFactorAuthenticationSecret200Response>(new("POST", "/api/users/two-factor-authentication"), cancellationToken);

    public Task<CreateUserStaffNote201Response> CreateUserStaffNoteAsync(int id, UserCreatedStaffNote userCreatedStaffNote, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateUserStaffNote201Response>(new("POST", "/api/users/{id}/staff-notes")
        {
            PathParameters = [("id", id)],
            Body = userCreatedStaffNote,
        }, cancellationToken);

    public Task DeleteAPIKeyAsync(long id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/users/api-keys/{id}")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task DeleteUserStaffNoteAsync(int id, long staffNoteId, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/users/{id}/staff-notes/{staff_note_id}")
        {
            PathParameters = [("id", id), ("staff_note_id", staffNoteId)],
        }, cancellationToken);

    public Task DisableTwoFactorAuthenticationAsync(DisableTwoFactorAuthentication disableTwoFactorAuthentication, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/users/two-factor-authentication")
        {
            Body = disableTwoFactorAuthentication,
        }, cancellationToken);

    public Task DisableUserTwoFactorAuthenticationAsync(int id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/users/{id}/two-factor-authentication")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<HttpResponseMessage> DownloadUserTorrentsAsync(UserTorrentsArchiveKind type, CancellationToken cancellationToken = default) =>
        SendAsync(new("GET", "/api/users/me/torrents-archive")
        {
            Query =
            [
                ("type", type),
            ],
        }, cancellationToken);

    public Task EditUserAsync(EditedUser editedUser, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/users")
        {
            Body = editedUser,
        }, cancellationToken);

    public Task EditUserPermissionsAsync(int id, UpdatedUserPermissions updatedUserPermissions, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/users/{id}/permissions")
        {
            PathParameters = [("id", id)],
            Body = updatedUserPermissions,
        }, cancellationToken);

    public Task EditUserStaffNoteAsync(int id, long staffNoteId, EditedUserStaffNote editedUserStaffNote, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/users/{id}/staff-notes/{staff_note_id}")
        {
            PathParameters = [("id", id), ("staff_note_id", staffNoteId)],
            Body = editedUserStaffNote,
        }, cancellationToken);

    public Task<EnableTwoFactorAuthentication200Response> EnableTwoFactorAuthenticationAsync(EnableTwoFactorAuthentication enableTwoFactorAuthentication, CancellationToken cancellationToken = default) =>
        SendJsonAsync<EnableTwoFactorAuthentication200Response>(new("PUT", "/api/users/two-factor-authentication")
        {
            Body = enableTwoFactorAuthentication,
        }, cancellationToken);

    /// <summary>The API keys of the current user</summary>
    public Task<GetAPIKeys200Response> GetAPIKeysAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetAPIKeys200Response>(new("GET", "/api/users/api-keys"), cancellationToken);

    public Task<GetMe200Response> GetMeAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetMe200Response>(new("GET", "/api/users/me"), cancellationToken);

    public Task<GetTorrentActivitiesOverview200Response> GetTorrentActivitiesOverviewAsync(int hoursSeedingPerDay, SeedersPerTorrent seedersPerTorrent, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetTorrentActivitiesOverview200Response>(new("GET", "/api/users/torrent-activities/overview")
        {
            Query =
            [
                ("hours_seeding_per_day", hoursSeedingPerDay),
                ("seeders_per_torrent", seedersPerTorrent),
            ],
        }, cancellationToken);

    public Task<GetUser200Response> GetUserAsync(int id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetUser200Response>(new("GET", "/api/users")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task<GetUserPermissions200Response> GetUserPermissionsAsync(int id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetUserPermissions200Response>(new("GET", "/api/users/{id}/permissions")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    /// <summary>The registration ip of the user and its stored check</summary>
    public Task<GetUserRegistrationIp200Response> GetUserRegistrationIpAsync(int id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetUserRegistrationIp200Response>(new("GET", "/api/users/{id}/registration-ip")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<GetUserSettings200Response> GetUserSettingsAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetUserSettings200Response>(new("GET", "/api/users/settings"), cancellationToken);

    public Task<GetUserStaffNotes200Response> GetUserStaffNotesAsync(int id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetUserStaffNotes200Response>(new("GET", "/api/users/{id}/staff-notes")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<GetUserTorrentActivities200Response> GetUserTorrentActivitiesAsync(int page, int pageSize, bool includeUnseededTorrents, TorrentActivityOrderByColumn orderByColumn, OrderByDirection orderByDirection, int hoursSeedingPerDay, SeedersPerTorrent seedersPerTorrent, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetUserTorrentActivities200Response>(new("GET", "/api/users/torrent-activities")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("include_unseeded_torrents", includeUnseededTorrents),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
                ("hours_seeding_per_day", hoursSeedingPerDay),
                ("seeders_per_torrent", seedersPerTorrent),
            ],
        }, cancellationToken);

    public Task LockUserClassAsync(int id, UserClassLockStatus userClassLockStatus, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/users/{id}/lock-class")
        {
            PathParameters = [("id", id)],
            Body = userClassLockStatus,
        }, cancellationToken);

    public Task RemoveUserWarningsAsync(int id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/users/{id}/warnings")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<ResetIRCPassword200Response> ResetIRCPasswordAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<ResetIRCPassword200Response>(new("PUT", "/api/users/irc"), cancellationToken);

    public Task<ResetPasskey200Response> ResetPasskeyAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<ResetPasskey200Response>(new("PUT", "/api/users/passkey"), cancellationToken);

    public Task<SearchBonusPointsLogs200Response> SearchBonusPointsLogsAsync(int page, int pageSize, BonusPointsLogOrderByColumn orderByColumn, OrderByDirection orderByDirection, string fromDate, string toDate, string actions, int userId, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchBonusPointsLogs200Response>(new("GET", "/api/users/bonus-points-logs")
        {
            Query =
            [
                ("page", page),
                ("page_size", pageSize),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
                ("from_date", fromDate),
                ("to_date", toDate),
                ("actions", actions),
                ("user_id", userId),
            ],
        }, cancellationToken);

    public Task SendEmailConfirmationLinkAsync(CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("POST", "/api/users/email-confirmation"), cancellationToken);

    public Task SetUserCustomTitleAsync(int id, UpdateUserCustomTitle updateUserCustomTitle, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/users/{id}/custom-title")
        {
            PathParameters = [("id", id)],
            Body = updateUserCustomTitle,
        }, cancellationToken);

    public Task SetUserRegistrationIpCheckAsync(int id, IpCheck ipCheck, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/users/{id}/registration-ip")
        {
            PathParameters = [("id", id)],
            Body = ipCheck,
        }, cancellationToken);

    public Task StaffEditUserAsync(int id, EditedUser editedUser, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/users/{id}/profile")
        {
            PathParameters = [("id", id)],
            Body = editedUser,
        }, cancellationToken);

    public Task UpdateUploadedTorrentsAnonymityAsync(UpdateUploadedTorrentsAnonymity updateUploadedTorrentsAnonymity, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/users/uploaded-torrents-anonymity")
        {
            Body = updateUploadedTorrentsAnonymity,
        }, cancellationToken);

    public Task UpdateUserSettingsAsync(UserSettings userSettings, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("PUT", "/api/users/settings")
        {
            Body = userSettings,
        }, cancellationToken);

    public Task<WarnUser201Response> WarnUserAsync(UserCreatedUserWarning userCreatedUserWarning, CancellationToken cancellationToken = default) =>
        SendJsonAsync<WarnUser201Response>(new("POST", "/api/users/warn")
        {
            Body = userCreatedUserWarning,
        }, cancellationToken);
}
