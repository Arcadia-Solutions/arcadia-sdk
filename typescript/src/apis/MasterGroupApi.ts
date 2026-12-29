import { BaseAPI } from '../runtime.js';
import type { CreateMasterGroup201Response, UserCreatedMasterGroup } from '../models/index.js';

export class MasterGroupApi extends BaseAPI {
    async createMasterGroup(params: { body: UserCreatedMasterGroup; }, init?: RequestInit): Promise<CreateMasterGroup201Response> {
        const response = await this.send('POST', '/api/master-groups', { body: params.body, }, init);
        return response.json();
    }
}
