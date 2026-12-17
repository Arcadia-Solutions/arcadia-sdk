import { BaseAPI } from '../runtime.js';
import type { CreateGift200Response, UserCreatedGift } from '../models/index.js';

export class GiftApi extends BaseAPI {
    async createGift(params: { body: UserCreatedGift; }, init?: RequestInit): Promise<CreateGift200Response> {
        const response = await this.send('POST', '/api/gifts', { body: params.body, }, init);
        return response.json();
    }
}
