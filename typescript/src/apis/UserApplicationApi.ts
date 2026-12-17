import { BaseAPI } from '../runtime.js';
import type { CreateUserApplication201Response, GetUserApplications200Response, UpdateUserApplication, UserCreatedUserApplication } from '../models/index.js';

export class UserApplicationApi extends BaseAPI {
    async createUserApplication(params: { body: UserCreatedUserApplication; }, init?: RequestInit): Promise<CreateUserApplication201Response> {
        const response = await this.send('POST', '/api/auth/apply', { body: params.body, }, init);
        return response.json();
    }
    async getUserApplications(params: { page_size?: number; page?: number; status?: string; }, init?: RequestInit): Promise<GetUserApplications200Response> {
        const response = await this.send('GET', '/api/user-applications', { query: { page_size: params.page_size, page: params.page, status: params.status }, }, init);
        return response.json();
    }
    async updateUserApplicationStatus(params: { body: UpdateUserApplication; }, init?: RequestInit): Promise<CreateUserApplication201Response> {
        const response = await this.send('PUT', '/api/user-applications', { body: params.body, }, init);
        return response.json();
    }
}
