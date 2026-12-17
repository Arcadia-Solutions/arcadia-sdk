import { BaseAPI } from '../runtime.js';
import type { OrderByDirection, SearchUnauthorizedAccessLogs200Response, UnauthorizedAccessSortByColumn, UserPermission } from '../models/index.js';

export class UnauthorizedAccessApi extends BaseAPI {
    async searchUnauthorizedAccessLogs(params: { from_date: string; to_date: string; sort_by_column: UnauthorizedAccessSortByColumn; sort_by_direction: OrderByDirection; page: number; page_size: number; user_id?: number; permission?: UserPermission; }, init?: RequestInit): Promise<SearchUnauthorizedAccessLogs200Response> {
        const response = await this.send('GET', '/api/unauthorized-access', { query: { user_id: params.user_id, from_date: params.from_date, to_date: params.to_date, permission: params.permission, sort_by_column: params.sort_by_column, sort_by_direction: params.sort_by_direction, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
}
