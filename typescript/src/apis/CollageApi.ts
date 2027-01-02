import { BaseAPI } from '../runtime.js';
import type { EditCollage200Response, EditedCollage, GetCollage200Response, InsertsEntriesIntoACollage201Response, UserCreatedCollage, UserCreatedCollageEntry } from '../models/index.js';

export class CollageApi extends BaseAPI {
    async createCollage(params: { body: UserCreatedCollage; }, init?: RequestInit): Promise<EditCollage200Response> {
        const response = await this.send('POST', '/api/collages', { body: params.body, }, init);
        return response.json();
    }
    async deleteCollage(params: { collage_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/collages', { query: { collage_id: params.collage_id }, }, init);
    }
    async deleteCollageEntry(params: { collage_id: number; title_group_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/collages/entries', { query: { collage_id: params.collage_id, title_group_id: params.title_group_id }, }, init);
    }
    async editCollage(params: { body: EditedCollage; }, init?: RequestInit): Promise<EditCollage200Response> {
        const response = await this.send('PUT', '/api/collages', { body: params.body, }, init);
        return response.json();
    }
    async getCollage(params: { id: number; }, init?: RequestInit): Promise<GetCollage200Response> {
        const response = await this.send('GET', '/api/collages', { query: { id: params.id }, }, init);
        return response.json();
    }
    /** Returns the collages the entries were added to */
    async insertsEntriesIntoACollage(params: { body: Array<UserCreatedCollageEntry>; }, init?: RequestInit): Promise<InsertsEntriesIntoACollage201Response> {
        const response = await this.send('POST', '/api/collages/entries', { body: params.body, }, init);
        return response.json();
    }
}
