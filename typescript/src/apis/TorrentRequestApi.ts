import { BaseAPI } from '../runtime.js';
import type { CreateTorrentRequest200Response, CreateTorrentRequestComment201Response, CreateTorrentRequestVote200Response, FillTorrentRequest200Response, GetTorrentRequest200Response, TorrentRequestFill, TorrentRequestToDelete, TorrentRequestUnfill, UserCreatedTorrentRequest, UserCreatedTorrentRequestComment, UserCreatedTorrentRequestVote } from '../models/index.js';

export class TorrentRequestApi extends BaseAPI {
    async createTorrentRequest(params: { body: UserCreatedTorrentRequest; }, init?: RequestInit): Promise<CreateTorrentRequest200Response> {
        const response = await this.send('POST', '/api/torrent-requests', { body: params.body, }, init);
        return response.json();
    }
    async createTorrentRequestComment(params: { body: UserCreatedTorrentRequestComment; }, init?: RequestInit): Promise<CreateTorrentRequestComment201Response> {
        const response = await this.send('POST', '/api/torrent-requests/comment', { body: params.body, }, init);
        return response.json();
    }
    async createTorrentRequestVote(params: { body: UserCreatedTorrentRequestVote; }, init?: RequestInit): Promise<CreateTorrentRequestVote200Response> {
        const response = await this.send('POST', '/api/torrent-requests/vote', { body: params.body, }, init);
        return response.json();
    }
    async deleteTorrentRequest(params: { body: TorrentRequestToDelete; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/torrent-requests', { body: params.body, }, init);
    }
    async deleteTorrentRequestComment(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/torrent-requests/comment/{id}', { path: { id: params.id }, }, init);
    }
    async fillTorrentRequest(params: { body: TorrentRequestFill; }, init?: RequestInit): Promise<FillTorrentRequest200Response> {
        const response = await this.send('POST', '/api/torrent-requests/fill', { body: params.body, }, init);
        return response.json();
    }
    async getTorrentRequest(params: { id: number; }, init?: RequestInit): Promise<GetTorrentRequest200Response> {
        const response = await this.send('GET', '/api/torrent-requests', { query: { id: params.id }, }, init);
        return response.json();
    }
    async unfillTorrentRequest(params: { body: TorrentRequestUnfill; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/torrent-requests/unfill', { body: params.body, }, init);
    }
}
