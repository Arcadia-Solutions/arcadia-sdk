import { BaseAPI } from '../runtime.js';
import type { CreateInvitation200Response, InvitationSearchOrderByColumn, OrderByDirection, SearchSentInvitations200Response, SentInvitation } from '../models/index.js';

export class InvitationApi extends BaseAPI {
    async createInvitation(params: { body: SentInvitation; }, init?: RequestInit): Promise<CreateInvitation200Response> {
        const response = await this.send('POST', '/api/invitations', { body: params.body, }, init);
        return response.json();
    }
    async searchSentInvitations(params: { inviter_notes: string; page: number; page_size: number; order_by_column: InvitationSearchOrderByColumn; order_by_direction: OrderByDirection; show_foreign_invitations: boolean; receiver_username?: string | null; }, init?: RequestInit): Promise<SearchSentInvitations200Response> {
        const response = await this.send('GET', '/api/invitations', { query: { receiver_username: params.receiver_username, inviter_notes: params.inviter_notes, page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction, show_foreign_invitations: params.show_foreign_invitations }, }, init);
        return response.json();
    }
}
