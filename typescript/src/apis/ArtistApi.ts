import { BaseAPI } from '../runtime.js';
import type { CreateArtists201Response, EditArtist200Response, EditedArtist, GetArtist200Response, UserCreatedArtist } from '../models/index.js';

export class ArtistApi extends BaseAPI {
    async createArtists(params: { body: Array<UserCreatedArtist>; }, init?: RequestInit): Promise<CreateArtists201Response> {
        const response = await this.send('POST', '/api/artists', { body: params.body, }, init);
        return response.json();
    }
    async deleteArtist(params: { artist_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/artists', { query: { artist_id: params.artist_id }, }, init);
    }
    async editArtist(params: { body: EditedArtist; }, init?: RequestInit): Promise<EditArtist200Response> {
        const response = await this.send('PUT', '/api/artists', { body: params.body, }, init);
        return response.json();
    }
    async getArtist(params: { id: number; }, init?: RequestInit): Promise<GetArtist200Response> {
        const response = await this.send('GET', '/api/artists', { query: { id: params.id }, }, init);
        return response.json();
    }
}
