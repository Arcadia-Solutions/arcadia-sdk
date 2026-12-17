import { BaseAPI } from '../runtime.js';
import type { OrderByDirection, SearchUserEditChangeLogs200Response, UserEditChangeLogSortByColumn } from '../models/index.js';

export class UserEditChangeLogsApi extends BaseAPI {
    async deleteAllUserEditChangeLogs(init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/user-edit-change-logs/all', { }, init);
    }
    async deleteUserEditChangeLog(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/user-edit-change-logs', { query: { id: params.id }, }, init);
    }
    async searchUserEditChangeLogs(params: { sort_by_column: UserEditChangeLogSortByColumn; sort_by_direction: OrderByDirection; page: number; page_size: number; user_id?: number; item_type?: string; }, init?: RequestInit): Promise<SearchUserEditChangeLogs200Response> {
        const response = await this.send('GET', '/api/user-edit-change-logs', { query: { user_id: params.user_id, item_type: params.item_type, sort_by_column: params.sort_by_column, sort_by_direction: params.sort_by_direction, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
}
