import { BaseAPI } from '../runtime.js';
import type { EditEditionGroup200Response, EditedEditionGroup, UserCreatedEditionGroup } from '../models/index.js';

export class EditionGroupApi extends BaseAPI {
    async createEditionGroup(params: { body: UserCreatedEditionGroup; }, init?: RequestInit): Promise<EditEditionGroup200Response> {
        const response = await this.send('POST', '/api/edition-groups', { body: params.body, }, init);
        return response.json();
    }
    async deleteEditionGroup(params: { edition_group_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/edition-groups', { query: { edition_group_id: params.edition_group_id }, }, init);
    }
    async editEditionGroup(params: { body: EditedEditionGroup; }, init?: RequestInit): Promise<EditEditionGroup200Response> {
        const response = await this.send('PUT', '/api/edition-groups', { body: params.body, }, init);
        return response.json();
    }
}
