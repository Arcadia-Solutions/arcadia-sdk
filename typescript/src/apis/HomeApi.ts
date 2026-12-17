import { BaseAPI } from '../runtime.js';
import type { GetHomeData200Response } from '../models/index.js';

export class HomeApi extends BaseAPI {
    async getHomeData(init?: RequestInit): Promise<GetHomeData200Response> {
        const response = await this.send('GET', '/api/home', { }, init);
        return response.json();
    }
}
