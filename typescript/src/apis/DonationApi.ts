import { BaseAPI } from '../runtime.js';
import type { DeletedDonation, DonationOrderBy, EditDonation200Response, EditedDonation, OrderByDirection, SearchDonations200Response, UserCreatedDonation } from '../models/index.js';

export class DonationApi extends BaseAPI {
    async createDonation(params: { body: UserCreatedDonation; }, init?: RequestInit): Promise<EditDonation200Response> {
        const response = await this.send('POST', '/api/donations', { body: params.body, }, init);
        return response.json();
    }
    async deleteDonation(params: { body: DeletedDonation; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/donations', { body: params.body, }, init);
    }
    async editDonation(params: { body: EditedDonation; }, init?: RequestInit): Promise<EditDonation200Response> {
        const response = await this.send('PUT', '/api/donations', { body: params.body, }, init);
        return response.json();
    }
    async searchDonations(params: { page: number; page_size: number; donated_by_id?: number | null; created_by_id?: number | null; min_amount?: number | null; max_amount?: number | null; donated_at_start?: string | null; donated_at_end?: string | null; order_by_column?: DonationOrderBy; order_by_direction?: OrderByDirection; }, init?: RequestInit): Promise<SearchDonations200Response> {
        const response = await this.send('GET', '/api/donations', { query: { donated_by_id: params.donated_by_id, created_by_id: params.created_by_id, min_amount: params.min_amount, max_amount: params.max_amount, donated_at_start: params.donated_at_start, donated_at_end: params.donated_at_end, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
}
