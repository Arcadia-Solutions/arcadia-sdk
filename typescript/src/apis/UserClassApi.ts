import { BaseAPI } from '../runtime.js';
import type { CreateUserClass201Response, DeleteUserClass, EditedUserClass, GetAllUserClasses200Response, UserCreatedUserClass } from '../models/index.js';

export class UserClassApi extends BaseAPI {
    async createUserClass(params: { body: UserCreatedUserClass; }, init?: RequestInit): Promise<CreateUserClass201Response> {
        const response = await this.send('POST', '/api/user-classes', { body: params.body, }, init);
        return response.json();
    }
    async deleteUserClass(params: { name: string; body: DeleteUserClass; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/user-classes/{name}', { path: { name: params.name }, body: params.body, }, init);
    }
    async editUserClass(params: { name: string; body: EditedUserClass; }, init?: RequestInit): Promise<CreateUserClass201Response> {
        const response = await this.send('PUT', '/api/user-classes/{name}', { path: { name: params.name }, body: params.body, }, init);
        return response.json();
    }
    async getAllUserClasses(init?: RequestInit): Promise<GetAllUserClasses200Response> {
        const response = await this.send('GET', '/api/user-classes', { }, init);
        return response.json();
    }
}
