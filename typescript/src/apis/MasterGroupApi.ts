import { BaseAPI } from '../runtime.js';
import type { EditMasterGroup200Response, EditedMasterGroup, LinkTitleGroupsInMasterGroupRequest, RemoveTitleGroupFromMasterGroupRequest } from '../models/index.js';

export class MasterGroupApi extends BaseAPI {
    async editMasterGroup(params: { body: EditedMasterGroup; }, init?: RequestInit): Promise<EditMasterGroup200Response> {
        const response = await this.send('PUT', '/api/master-groups', { body: params.body, }, init);
        return response.json();
    }
    async linkTitleGroupsInMasterGroup(params: { body: LinkTitleGroupsInMasterGroupRequest; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/master-groups/title-group', { body: params.body, }, init);
    }
    async removeTitleGroupFromMasterGroup(params: { body: RemoveTitleGroupFromMasterGroupRequest; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/master-groups/title-group', { body: params.body, }, init);
    }
}
