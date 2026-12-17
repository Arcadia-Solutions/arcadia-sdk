import { BaseAPI } from '../runtime.js';
import type { OAuthAuthorize, OAuthAuthorize200Response, OAuthErrorResponse } from '../models/index.js';

export class OAuthApi extends BaseAPI {
    async oAuthAuthorize(params: { body: OAuthAuthorize; }, init?: RequestInit): Promise<OAuthAuthorize200Response> {
        const response = await this.send('POST', '/api/auth/oauth-authorize', { body: params.body, }, init);
        return response.json();
    }
}
