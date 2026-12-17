import { BaseAPI } from '../runtime.js';
import type { ArcadiaSettings, GetArcadiaSettings200Response, GetPublicArcadiaSettings200Response } from '../models/index.js';

export class ArcadiaSettingsApi extends BaseAPI {
    async getArcadiaSettings(init?: RequestInit): Promise<GetArcadiaSettings200Response> {
        const response = await this.send('GET', '/api/arcadia-settings', { }, init);
        return response.json();
    }
    async getPublicArcadiaSettings(init?: RequestInit): Promise<GetPublicArcadiaSettings200Response> {
        const response = await this.send('GET', '/api/arcadia-settings/public', { }, init);
        return response.json();
    }
    async updateArcadiaSettings(params: { body: ArcadiaSettings; }, init?: RequestInit): Promise<GetArcadiaSettings200Response> {
        const response = await this.send('PUT', '/api/arcadia-settings', { body: params.body, }, init);
        return response.json();
    }
}
