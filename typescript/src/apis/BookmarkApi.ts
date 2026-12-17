import { BaseAPI } from '../runtime.js';
import type { EditedTitleGroupBookmark, GetTitleGroupBookmark200Response, UserCreatedTitleGroupBookmark } from '../models/index.js';

export class BookmarkApi extends BaseAPI {
    async createTitleGroupBookmark(params: { body: UserCreatedTitleGroupBookmark; }, init?: RequestInit): Promise<GetTitleGroupBookmark200Response> {
        const response = await this.send('POST', '/api/title-group-bookmarks', { body: params.body, }, init);
        return response.json();
    }
    async editTitleGroupBookmark(params: { body: EditedTitleGroupBookmark; }, init?: RequestInit): Promise<GetTitleGroupBookmark200Response> {
        const response = await this.send('PUT', '/api/title-group-bookmarks', { body: params.body, }, init);
        return response.json();
    }
    async getTitleGroupBookmark(params: { id: number; }, init?: RequestInit): Promise<GetTitleGroupBookmark200Response> {
        const response = await this.send('GET', '/api/title-group-bookmarks', { query: { id: params.id }, }, init);
        return response.json();
    }
    async removeTitleGroupBookmark(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/title-group-bookmarks', { query: { id: params.id }, }, init);
    }
}
