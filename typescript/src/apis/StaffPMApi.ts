import { BaseAPI } from '../runtime.js';
import type { CreateStaffPM201Response, CreateStaffPMMessage201Response, GetStaffPM200Response, ListStaffPMs200Response, UserCreatedStaffPm, UserCreatedStaffPmMessage } from '../models/index.js';

export class StaffPMApi extends BaseAPI {
    async createStaffPM(params: { body: UserCreatedStaffPm; }, init?: RequestInit): Promise<CreateStaffPM201Response> {
        const response = await this.send('POST', '/api/staff-pms', { body: params.body, }, init);
        return response.json();
    }
    async createStaffPMMessage(params: { body: UserCreatedStaffPmMessage; }, init?: RequestInit): Promise<CreateStaffPMMessage201Response> {
        const response = await this.send('POST', '/api/staff-pms/messages', { body: params.body, }, init);
        return response.json();
    }
    async getStaffPM(params: { id: number; }, init?: RequestInit): Promise<GetStaffPM200Response> {
        const response = await this.send('GET', '/api/staff-pms/{id}', { path: { id: params.id }, }, init);
        return response.json();
    }
    async listStaffPMs(init?: RequestInit): Promise<ListStaffPMs200Response> {
        const response = await this.send('GET', '/api/staff-pms', { }, init);
        return response.json();
    }
    async resolveStaffPM(params: { id: number; }, init?: RequestInit): Promise<CreateStaffPM201Response> {
        const response = await this.send('PUT', '/api/staff-pms/{id}/resolve', { path: { id: params.id }, }, init);
        return response.json();
    }
    async unresolveStaffPM(params: { id: number; }, init?: RequestInit): Promise<CreateStaffPM201Response> {
        const response = await this.send('PUT', '/api/staff-pms/{id}/unresolve', { path: { id: params.id }, }, init);
        return response.json();
    }
}
