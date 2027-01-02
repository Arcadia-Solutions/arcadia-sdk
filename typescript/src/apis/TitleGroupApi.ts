import { BaseAPI } from '../runtime.js';
import type { CreateTitleGroupComment201Response, CreateTitleGroupRating201Response, EditTitleGroup200Response, EditedTitleGroup, EditedTitleGroupComment, EditedTitleGroupRating, GetTitleGroup200Response, RefetchTitleGroupPublicRatings200Response, RefetchTitleGroupPublicRatingsRequest, SearchTitleGroupInfo200Response, SimilarTitleGroupsLink, UserCreatedTitleGroup, UserCreatedTitleGroupComment, UserCreatedTitleGroupRating } from '../models/index.js';

export class TitleGroupApi extends BaseAPI {
    async createTitleGroup(params: { body: UserCreatedTitleGroup; }, init?: RequestInit): Promise<EditTitleGroup200Response> {
        const response = await this.send('POST', '/api/title-groups', { body: params.body, }, init);
        return response.json();
    }
    async createTitleGroupComment(params: { body: UserCreatedTitleGroupComment; }, init?: RequestInit): Promise<CreateTitleGroupComment201Response> {
        const response = await this.send('POST', '/api/title-groups/comments', { body: params.body, }, init);
        return response.json();
    }
    async createTitleGroupRating(params: { body: UserCreatedTitleGroupRating; }, init?: RequestInit): Promise<CreateTitleGroupRating201Response> {
        const response = await this.send('POST', '/api/title-groups/ratings', { body: params.body, }, init);
        return response.json();
    }
    async deleteTitleGroup(params: { title_group_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/title-groups', { query: { title_group_id: params.title_group_id }, }, init);
    }
    async deleteTitleGroupComment(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/title-groups/comments/{id}', { path: { id: params.id }, }, init);
    }
    async deleteTitleGroupRating(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/title-groups/ratings/{id}', { path: { id: params.id }, }, init);
    }
    async editTitleGroup(params: { body: EditedTitleGroup; }, init?: RequestInit): Promise<EditTitleGroup200Response> {
        const response = await this.send('PUT', '/api/title-groups', { body: params.body, }, init);
        return response.json();
    }
    async editTitleGroupComment(params: { id: number; body: EditedTitleGroupComment; }, init?: RequestInit): Promise<CreateTitleGroupComment201Response> {
        const response = await this.send('PUT', '/api/title-groups/comments/{id}', { path: { id: params.id }, body: params.body, }, init);
        return response.json();
    }
    async editTitleGroupRating(params: { id: number; body: EditedTitleGroupRating; }, init?: RequestInit): Promise<CreateTitleGroupRating201Response> {
        const response = await this.send('PUT', '/api/title-groups/ratings/{id}', { path: { id: params.id }, body: params.body, }, init);
        return response.json();
    }
    async getTitleGroup(params: { id: number; }, init?: RequestInit): Promise<GetTitleGroup200Response> {
        const response = await this.send('GET', '/api/title-groups', { query: { id: params.id }, }, init);
        return response.json();
    }
    async getTitleGroupInfoLite(params: { id: number; }, init?: RequestInit): Promise<SearchTitleGroupInfo200Response> {
        const response = await this.send('GET', '/api/title-groups/lite', { query: { id: params.id }, }, init);
        return response.json();
    }
    async linkSimilarTitleGroups(params: { body: SimilarTitleGroupsLink; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/title-groups/similar', { body: params.body, }, init);
    }
    async mergeTitleGroups(params: { source_title_group_id: number; target_title_group_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/title-groups/merge', { query: { source_title_group_id: params.source_title_group_id, target_title_group_id: params.target_title_group_id }, }, init);
    }
    /** Asks the providers for the ratings, and returns the title group\'s ratings and the failures of the providers */
    async refetchTitleGroupPublicRatings(params: { body: RefetchTitleGroupPublicRatingsRequest; }, init?: RequestInit): Promise<RefetchTitleGroupPublicRatings200Response> {
        const response = await this.send('POST', '/api/title-groups/public-ratings/refetch', { body: params.body, }, init);
        return response.json();
    }
    async unlinkSimilarTitleGroups(params: { body: SimilarTitleGroupsLink; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/title-groups/similar', { body: params.body, }, init);
    }
}
