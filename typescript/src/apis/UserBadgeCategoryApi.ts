import { BaseAPI } from '../runtime.js';
import type { EditUserBadgeCategory200Response, EditedUserBadgeCategory, ListUserBadgeCategories200Response, UserCreatedUserBadgeCategory } from '../models/index.js';

export class UserBadgeCategoryApi extends BaseAPI {
    async createUserBadgeCategory(params: { body: UserCreatedUserBadgeCategory; }, init?: RequestInit): Promise<EditUserBadgeCategory200Response> {
        const response = await this.send('POST', '/api/user-badge-categories', { body: params.body, }, init);
        return response.json();
    }
    async deleteUserBadgeCategory(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/user-badge-categories/{id}', { path: { id: params.id }, }, init);
    }
    async editUserBadgeCategory(params: { body: EditedUserBadgeCategory; }, init?: RequestInit): Promise<EditUserBadgeCategory200Response> {
        const response = await this.send('PUT', '/api/user-badge-categories', { body: params.body, }, init);
        return response.json();
    }
    async listUserBadgeCategories(init?: RequestInit): Promise<ListUserBadgeCategories200Response> {
        const response = await this.send('GET', '/api/user-badge-categories', { }, init);
        return response.json();
    }
}
