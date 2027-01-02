import { BaseAPI } from '../runtime.js';
import type { CheckMissingRegistrationIps200Response, DeleteEmptyTitleGroups200Response, DeleteEmptyTitleGroupsRequest, FetchMissingPublicRatings200Response, GetEmptyTitleGroups200Response, RehashTorrentsWithSourceTag200Response } from '../models/index.js';

export class MaintenanceToolsApi extends BaseAPI {
    /** Checks and stores the registration ips that were never checked */
    async checkMissingRegistrationIps(init?: RequestInit): Promise<CheckMissingRegistrationIps200Response> {
        const response = await this.send('POST', '/api/maintenance-tools/check-missing-registration-ips', { }, init);
        return response.json();
    }
    /** Deletes the title groups without any undeleted torrent nor torrent request */
    async deleteEmptyTitleGroups(params: { body: DeleteEmptyTitleGroupsRequest; }, init?: RequestInit): Promise<DeleteEmptyTitleGroups200Response> {
        const response = await this.send('POST', '/api/maintenance-tools/delete-empty-title-groups', { body: params.body, }, init);
        return response.json();
    }
    /** Creates the missing ratings of every title group\'s external links, they are fetched in the background */
    async fetchMissingPublicRatings(init?: RequestInit): Promise<FetchMissingPublicRatings200Response> {
        const response = await this.send('POST', '/api/maintenance-tools/fetch-missing-public-ratings', { }, init);
        return response.json();
    }
    /** The title groups without any undeleted torrent nor torrent request */
    async getEmptyTitleGroups(params: { created_after?: string | null; created_before?: string | null; count_only?: boolean; }, init?: RequestInit): Promise<GetEmptyTitleGroups200Response> {
        const response = await this.send('GET', '/api/maintenance-tools/empty-title-groups', { query: { created_after: params.created_after, created_before: params.created_before, count_only: params.count_only }, }, init);
        return response.json();
    }
    async recomputeCachedAmounts(init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/maintenance-tools/recompute-cached-amounts', { }, init);
    }
    async rehashTorrentsWithSourceTag(init?: RequestInit): Promise<RehashTorrentsWithSourceTag200Response> {
        const response = await this.send('POST', '/api/maintenance-tools/rehash-torrents', { }, init);
        return response.json();
    }
}
