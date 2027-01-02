import { BaseAPI } from '../runtime.js';
import type { BonusPointsLogOrderByColumn, CheckUserRegistrationIp200Response, CreateAPIKey201Response, CreatePasswordResetToken201Response, CreateTwoFactorAuthenticationSecret200Response, CreateUserStaffNote201Response, DisableTwoFactorAuthentication, EditedUser, EditedUserStaffNote, EnableTwoFactorAuthentication, EnableTwoFactorAuthentication200Response, GetAPIKeys200Response, GetMe200Response, GetTorrentActivitiesOverview200Response, GetUser200Response, GetUserPermissions200Response, GetUserRegistrationIp200Response, GetUserSettings200Response, GetUserStaffNotes200Response, GetUserTorrentActivities200Response, IpCheck, Login200Response, OrderByDirection, ResetIRCPassword200Response, ResetPasskey200Response, SearchBonusPointsLogs200Response, SeedersPerTorrent, TorrentActivityOrderByColumn, UpdateUploadedTorrentsAnonymity, UpdateUserCustomTitle, UpdatedUserPermissions, UserChangedPassword, UserClassChange, UserClassLockStatus, UserCreatedAPIKey, UserCreatedStaffNote, UserCreatedUserWarning, UserSettings, UserTorrentsArchiveKind, WarnUser201Response } from '../models/index.js';

export class UserApi extends BaseAPI {
    async changeUserClass(params: { id: number; body: UserClassChange; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/users/{id}/class', { path: { id: params.id }, body: params.body, }, init);
    }
    async changeUserPassword(params: { body: UserChangedPassword; }, init?: RequestInit): Promise<Login200Response> {
        const response = await this.send('PUT', '/api/users/password', { body: params.body, }, init);
        return response.json();
    }
    /** The result of the check is not stored */
    async checkUserRegistrationIp(params: { id: number; }, init?: RequestInit): Promise<CheckUserRegistrationIp200Response> {
        const response = await this.send('GET', '/api/users/{id}/registration-ip/check', { path: { id: params.id }, }, init);
        return response.json();
    }
    async createAPIKey(params: { body: UserCreatedAPIKey; }, init?: RequestInit): Promise<CreateAPIKey201Response> {
        const response = await this.send('POST', '/api/users/api-keys', { body: params.body, }, init);
        return response.json();
    }
    async createIRCAccount(init?: RequestInit): Promise<ResetIRCPassword200Response> {
        const response = await this.send('POST', '/api/users/irc', { }, init);
        return response.json();
    }
    async createPasswordResetToken(params: { id: number; }, init?: RequestInit): Promise<CreatePasswordResetToken201Response> {
        const response = await this.send('POST', '/api/users/{id}/password-reset-token', { path: { id: params.id }, }, init);
        return response.json();
    }
    /** Returns a new secret, only saved once confirmed with a code of the TOTP app */
    async createTwoFactorAuthenticationSecret(init?: RequestInit): Promise<CreateTwoFactorAuthenticationSecret200Response> {
        const response = await this.send('POST', '/api/users/two-factor-authentication', { }, init);
        return response.json();
    }
    async createUserStaffNote(params: { id: number; body: UserCreatedStaffNote; }, init?: RequestInit): Promise<CreateUserStaffNote201Response> {
        const response = await this.send('POST', '/api/users/{id}/staff-notes', { path: { id: params.id }, body: params.body, }, init);
        return response.json();
    }
    async deleteAPIKey(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/users/api-keys/{id}', { path: { id: params.id }, }, init);
    }
    async deleteUserStaffNote(params: { id: number; staff_note_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/users/{id}/staff-notes/{staff_note_id}', { path: { id: params.id, staff_note_id: params.staff_note_id }, }, init);
    }
    async disableTwoFactorAuthentication(params: { body: DisableTwoFactorAuthentication; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/users/two-factor-authentication', { body: params.body, }, init);
    }
    async disableUserTwoFactorAuthentication(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/users/{id}/two-factor-authentication', { path: { id: params.id }, }, init);
    }
    async downloadUserTorrents(params: { type: UserTorrentsArchiveKind; }, init?: RequestInit): Promise<Response> {
        return this.send('GET', '/api/users/me/torrents-archive', { query: { type: params.type }, }, init);
    }
    async editUser(params: { body: EditedUser; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/users', { body: params.body, }, init);
    }
    async editUserPermissions(params: { id: number; body: UpdatedUserPermissions; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/users/{id}/permissions', { path: { id: params.id }, body: params.body, }, init);
    }
    async editUserStaffNote(params: { id: number; staff_note_id: number; body: EditedUserStaffNote; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/users/{id}/staff-notes/{staff_note_id}', { path: { id: params.id, staff_note_id: params.staff_note_id }, body: params.body, }, init);
    }
    async enableTwoFactorAuthentication(params: { body: EnableTwoFactorAuthentication; }, init?: RequestInit): Promise<EnableTwoFactorAuthentication200Response> {
        const response = await this.send('PUT', '/api/users/two-factor-authentication', { body: params.body, }, init);
        return response.json();
    }
    /** The API keys of the current user */
    async getAPIKeys(init?: RequestInit): Promise<GetAPIKeys200Response> {
        const response = await this.send('GET', '/api/users/api-keys', { }, init);
        return response.json();
    }
    async getMe(init?: RequestInit): Promise<GetMe200Response> {
        const response = await this.send('GET', '/api/users/me', { }, init);
        return response.json();
    }
    async getTorrentActivitiesOverview(params: { hours_seeding_per_day: number; seeders_per_torrent: SeedersPerTorrent; }, init?: RequestInit): Promise<GetTorrentActivitiesOverview200Response> {
        const response = await this.send('GET', '/api/users/torrent-activities/overview', { query: { hours_seeding_per_day: params.hours_seeding_per_day, seeders_per_torrent: params.seeders_per_torrent }, }, init);
        return response.json();
    }
    async getUser(params: { id: number; }, init?: RequestInit): Promise<GetUser200Response> {
        const response = await this.send('GET', '/api/users', { query: { id: params.id }, }, init);
        return response.json();
    }
    async getUserPermissions(params: { id: number; }, init?: RequestInit): Promise<GetUserPermissions200Response> {
        const response = await this.send('GET', '/api/users/{id}/permissions', { path: { id: params.id }, }, init);
        return response.json();
    }
    /** The registration ip of the user and its stored check */
    async getUserRegistrationIp(params: { id: number; }, init?: RequestInit): Promise<GetUserRegistrationIp200Response> {
        const response = await this.send('GET', '/api/users/{id}/registration-ip', { path: { id: params.id }, }, init);
        return response.json();
    }
    async getUserSettings(init?: RequestInit): Promise<GetUserSettings200Response> {
        const response = await this.send('GET', '/api/users/settings', { }, init);
        return response.json();
    }
    async getUserStaffNotes(params: { id: number; }, init?: RequestInit): Promise<GetUserStaffNotes200Response> {
        const response = await this.send('GET', '/api/users/{id}/staff-notes', { path: { id: params.id }, }, init);
        return response.json();
    }
    async getUserTorrentActivities(params: { page: number; page_size: number; include_unseeded_torrents: boolean; order_by_column: TorrentActivityOrderByColumn; order_by_direction: OrderByDirection; hours_seeding_per_day: number; seeders_per_torrent: SeedersPerTorrent; }, init?: RequestInit): Promise<GetUserTorrentActivities200Response> {
        const response = await this.send('GET', '/api/users/torrent-activities', { query: { page: params.page, page_size: params.page_size, include_unseeded_torrents: params.include_unseeded_torrents, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction, hours_seeding_per_day: params.hours_seeding_per_day, seeders_per_torrent: params.seeders_per_torrent }, }, init);
        return response.json();
    }
    async lockUserClass(params: { id: number; body: UserClassLockStatus; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/users/{id}/lock-class', { path: { id: params.id }, body: params.body, }, init);
    }
    async removeUserWarnings(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/users/{id}/warnings', { path: { id: params.id }, }, init);
    }
    async resetIRCPassword(init?: RequestInit): Promise<ResetIRCPassword200Response> {
        const response = await this.send('PUT', '/api/users/irc', { }, init);
        return response.json();
    }
    async resetPasskey(init?: RequestInit): Promise<ResetPasskey200Response> {
        const response = await this.send('PUT', '/api/users/passkey', { }, init);
        return response.json();
    }
    async searchBonusPointsLogs(params: { page: number; page_size: number; order_by_column: BonusPointsLogOrderByColumn; order_by_direction: OrderByDirection; from_date: string; to_date: string; actions: string; user_id: number; }, init?: RequestInit): Promise<SearchBonusPointsLogs200Response> {
        const response = await this.send('GET', '/api/users/bonus-points-logs', { query: { page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction, from_date: params.from_date, to_date: params.to_date, actions: params.actions, user_id: params.user_id }, }, init);
        return response.json();
    }
    async sendEmailConfirmationLink(init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/users/email-confirmation', { }, init);
    }
    async setUserCustomTitle(params: { id: number; body: UpdateUserCustomTitle; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/users/{id}/custom-title', { path: { id: params.id }, body: params.body, }, init);
    }
    async setUserRegistrationIpCheck(params: { id: number; body: IpCheck; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/users/{id}/registration-ip', { path: { id: params.id }, body: params.body, }, init);
    }
    async staffEditUser(params: { id: number; body: EditedUser; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/users/{id}/profile', { path: { id: params.id }, body: params.body, }, init);
    }
    async updateUploadedTorrentsAnonymity(params: { body: UpdateUploadedTorrentsAnonymity; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/users/uploaded-torrents-anonymity', { body: params.body, }, init);
    }
    async updateUserSettings(params: { body: UserSettings; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/users/settings', { body: params.body, }, init);
    }
    async warnUser(params: { body: UserCreatedUserWarning; }, init?: RequestInit): Promise<WarnUser201Response> {
        const response = await this.send('POST', '/api/users/warn', { body: params.body, }, init);
        return response.json();
    }
}
