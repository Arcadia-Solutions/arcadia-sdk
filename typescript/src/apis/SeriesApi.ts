import { BaseAPI } from '../runtime.js';
import type { AddTitleGroupToSeries200Response, AddTitleGroupToSeriesRequest, EditSeries200Response, EditedSeries, GetSeries200Response, RemoveTitleGroupFromSeriesRequest, UserCreatedSeries } from '../models/index.js';

export class SeriesApi extends BaseAPI {
    async addTitleGroupToSeries(params: { body: AddTitleGroupToSeriesRequest; }, init?: RequestInit): Promise<AddTitleGroupToSeries200Response> {
        const response = await this.send('POST', '/api/series/title-group', { body: params.body, }, init);
        return response.json();
    }
    async createSeries(params: { body: UserCreatedSeries; }, init?: RequestInit): Promise<EditSeries200Response> {
        const response = await this.send('POST', '/api/series', { body: params.body, }, init);
        return response.json();
    }
    async deleteSeries(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/series', { query: { id: params.id }, }, init);
    }
    async editSeries(params: { body: EditedSeries; }, init?: RequestInit): Promise<EditSeries200Response> {
        const response = await this.send('PUT', '/api/series', { body: params.body, }, init);
        return response.json();
    }
    async getSeries(params: { id: number; }, init?: RequestInit): Promise<GetSeries200Response> {
        const response = await this.send('GET', '/api/series', { query: { id: params.id }, }, init);
        return response.json();
    }
    async removeTitleGroupFromSeries(params: { body: RemoveTitleGroupFromSeriesRequest; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/series/title-group', { body: params.body, }, init);
    }
}
