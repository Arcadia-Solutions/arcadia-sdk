import { BaseAPI } from '../runtime.js';
import type { AwardUserBadge201Response, EditUserBadge200Response, EditedUserBadge, ListUserBadges200Response, ListUserEarnedBadges200Response, ReorderUserBadges, UserBadgeManualAward, UserCreatedUserBadge } from '../models/index.js';

export class UserBadgeApi extends BaseAPI {
    async awardUserBadge(params: { body: UserBadgeManualAward; }, init?: RequestInit): Promise<AwardUserBadge201Response> {
        const response = await this.send('POST', '/api/user-badges/award', { body: params.body, }, init);
        return response.json();
    }
    async createUserBadge(params: { body: UserCreatedUserBadge; }, init?: RequestInit): Promise<EditUserBadge200Response> {
        const response = await this.send('POST', '/api/user-badges', { body: params.body, }, init);
        return response.json();
    }
    async deleteUserBadge(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/user-badges/{id}', { path: { id: params.id }, }, init);
    }
    async editUserBadge(params: { body: EditedUserBadge; }, init?: RequestInit): Promise<EditUserBadge200Response> {
        const response = await this.send('PUT', '/api/user-badges', { body: params.body, }, init);
        return response.json();
    }
    /** The secret badges are hidden from the viewers lacking the `view_invisible_user_badges` permission */
    async listUserBadges(init?: RequestInit): Promise<ListUserBadges200Response> {
        const response = await this.send('GET', '/api/user-badges', { }, init);
        return response.json();
    }
    /** The user and every badge they earned, most recently earned first */
    async listUserEarnedBadges(params: { user_id: number; }, init?: RequestInit): Promise<ListUserEarnedBadges200Response> {
        const response = await this.send('GET', '/api/user-badges/earned', { query: { user_id: params.user_id }, }, init);
        return response.json();
    }
    async reorderUserBadges(params: { body: ReorderUserBadges; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/user-badges/reorder', { body: params.body, }, init);
    }
    async revokeUserEarnedBadge(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/user-badges/award/{id}', { path: { id: params.id }, }, init);
    }
}
