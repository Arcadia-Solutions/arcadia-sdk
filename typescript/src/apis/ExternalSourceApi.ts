import { BaseAPI } from '../runtime.js';
import type { ContentType, GetExternalSourceData200Response } from '../models/index.js';

export class ExternalSourceApi extends BaseAPI {
    /** Gets the data of a resource from an external source, be it one bundled with arcadia or one provided by a plugin declared by the instance administrator. */
    async getExternalSourceData(params: { source_id: string; url: string; content_type?: ContentType | null; }, init?: RequestInit): Promise<GetExternalSourceData200Response> {
        const response = await this.send('GET', '/api/external-sources/{source_id}', { path: { source_id: params.source_id }, query: { url: params.url, content_type: params.content_type }, }, init);
        return response.json();
    }
}
