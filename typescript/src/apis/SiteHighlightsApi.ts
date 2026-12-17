import { BaseAPI } from '../runtime.js';
import type { CreateSiteHighlight, CreateSiteHighlight200Response, EditSiteHighlight, ListSiteHighlights200Response } from '../models/index.js';

export class SiteHighlightsApi extends BaseAPI {
    async createSiteHighlight(params: { body: CreateSiteHighlight; }, init?: RequestInit): Promise<CreateSiteHighlight200Response> {
        const response = await this.send('POST', '/api/site-highlights', { body: params.body, }, init);
        return response.json();
    }
    async deleteSiteHighlight(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/site-highlights/{id}', { path: { id: params.id }, }, init);
    }
    async editSiteHighlight(params: { id: number; body: EditSiteHighlight; }, init?: RequestInit): Promise<CreateSiteHighlight200Response> {
        const response = await this.send('PUT', '/api/site-highlights/{id}', { path: { id: params.id }, body: params.body, }, init);
        return response.json();
    }
    async listSiteHighlights(init?: RequestInit): Promise<ListSiteHighlights200Response> {
        const response = await this.send('GET', '/api/site-highlights', { }, init);
        return response.json();
    }
}
