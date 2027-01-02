import { BaseAPI } from '../runtime.js';
import type { CreateConversation201Response, CreateConversationMessage201Response, CreateMassConversation200Response, DeleteConversationsForm, GetConversation200Response, MassMessageRequest, UpdateConversationsReadStatusForm, UserCreatedConversation, UserCreatedConversationMessage } from '../models/index.js';

export class ConversationApi extends BaseAPI {
    /** Creates the conversation with its first message */
    async createConversation(params: { body: UserCreatedConversation; }, init?: RequestInit): Promise<CreateConversation201Response> {
        const response = await this.send('POST', '/api/conversations', { body: params.body, }, init);
        return response.json();
    }
    async createConversationMessage(params: { body: UserCreatedConversationMessage; }, init?: RequestInit): Promise<CreateConversationMessage201Response> {
        const response = await this.send('POST', '/api/conversations/messages', { body: params.body, }, init);
        return response.json();
    }
    async createMassConversation(params: { body: MassMessageRequest; }, init?: RequestInit): Promise<CreateMassConversation200Response> {
        const response = await this.send('POST', '/api/conversations/mass', { body: params.body, }, init);
        return response.json();
    }
    async deleteConversations(params: { body: DeleteConversationsForm; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/conversations', { body: params.body, }, init);
    }
    async getConversation(params: { id: number; }, init?: RequestInit): Promise<GetConversation200Response> {
        const response = await this.send('GET', '/api/conversations', { query: { id: params.id }, }, init);
        return response.json();
    }
    async updateConversationsReadStatus(params: { body: UpdateConversationsReadStatusForm; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/conversations/read-status', { body: params.body, }, init);
    }
}
