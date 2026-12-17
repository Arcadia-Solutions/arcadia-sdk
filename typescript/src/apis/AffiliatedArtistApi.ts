import { BaseAPI } from '../runtime.js';
import type { CreateArtistAffiliation200Response, RemoveAffiliatedArtistsForm, UserCreatedAffiliatedArtist } from '../models/index.js';

export class AffiliatedArtistApi extends BaseAPI {
    async createArtistAffiliation(params: { body: Array<UserCreatedAffiliatedArtist>; }, init?: RequestInit): Promise<CreateArtistAffiliation200Response> {
        const response = await this.send('POST', '/api/affiliated-artists', { body: params.body, }, init);
        return response.json();
    }
    async deleteArtistAffiliation(params: { body: RemoveAffiliatedArtistsForm; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/affiliated-artists', { body: params.body, }, init);
    }
}
