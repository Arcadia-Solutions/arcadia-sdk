import { BaseAPI } from '../runtime.js';
import type { EditCSSSheet200Response, EditedCssSheet, GetCSSSheets200Response, UserCreatedCssSheet } from '../models/index.js';

export class CssSheetApi extends BaseAPI {
    async createCSSSheet(params: { body: UserCreatedCssSheet; }, init?: RequestInit): Promise<EditCSSSheet200Response> {
        const response = await this.send('POST', '/api/css-sheets', { body: params.body, }, init);
        return response.json();
    }
    async editCSSSheet(params: { body: EditedCssSheet; }, init?: RequestInit): Promise<EditCSSSheet200Response> {
        const response = await this.send('PUT', '/api/css-sheets', { body: params.body, }, init);
        return response.json();
    }
    async getCSSSheet(params: { name: string; }, init?: RequestInit): Promise<EditCSSSheet200Response> {
        const response = await this.send('GET', '/api/css-sheets/{name}', { path: { name: params.name }, }, init);
        return response.json();
    }
    async getCSSSheetContent(params: { name: string; }, init?: RequestInit): Promise<Response> {
        return this.send('GET', '/api/css/{name}.css', { path: { name: params.name }, }, init);
    }
    async getCSSSheets(init?: RequestInit): Promise<GetCSSSheets200Response> {
        const response = await this.send('GET', '/api/css-sheets', { }, init);
        return response.json();
    }
}
