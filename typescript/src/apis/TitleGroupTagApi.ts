import { BaseAPI } from '../runtime.js';
import type { AppliedTitleGroupTag, ContentType, DeleteTitleGroupTagRequest, EditTitleGroupTag200Response, EditedTitleGroupTag, MergeTitleGroupTagsRequest, OrderByDirection, RemovedTitleGroupTag, RestoreTitleGroupTagRequest, SearchTitleGroupAppliedTags200Response, TitleGroupAppliedTagOrderByColumn, UserCreatedTitleGroupTag } from '../models/index.js';

export class TitleGroupTagApi extends BaseAPI {
    async applyTagToTitleGroup(params: { body: AppliedTitleGroupTag; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/title-group-tags/apply', { body: params.body, }, init);
    }
    async createTitleGroupTag(params: { body: UserCreatedTitleGroupTag; }, init?: RequestInit): Promise<EditTitleGroupTag200Response> {
        const response = await this.send('POST', '/api/title-group-tags', { body: params.body, }, init);
        return response.json();
    }
    async deleteTitleGroupTag(params: { body: DeleteTitleGroupTagRequest; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/title-group-tags', { body: params.body, }, init);
    }
    async editTitleGroupTag(params: { body: EditedTitleGroupTag; }, init?: RequestInit): Promise<EditTitleGroupTag200Response> {
        const response = await this.send('PUT', '/api/title-group-tags', { body: params.body, }, init);
        return response.json();
    }
    async mergeTitleGroupTags(params: { body: MergeTitleGroupTagsRequest; }, init?: RequestInit): Promise<EditTitleGroupTag200Response> {
        const response = await this.send('POST', '/api/title-group-tags/merge', { body: params.body, }, init);
        return response.json();
    }
    async removeTagFromTitleGroup(params: { body: RemovedTitleGroupTag; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/title-group-tags/remove', { body: params.body, }, init);
    }
    async restoreTitleGroupTag(params: { body: RestoreTitleGroupTagRequest; }, init?: RequestInit): Promise<EditTitleGroupTag200Response> {
        const response = await this.send('PUT', '/api/title-group-tags/restore', { body: params.body, }, init);
        return response.json();
    }
    async searchTitleGroupAppliedTags(params: { exclude_title_group_creator: boolean; page: number; page_size: number; order_by_column: TitleGroupAppliedTagOrderByColumn; order_by_direction: OrderByDirection; tag_name?: string; username?: string; title_group_name?: string; content_type?: ContentType; user_applied_tags_after?: string; user_applied_tags_before?: string; }, init?: RequestInit): Promise<SearchTitleGroupAppliedTags200Response> {
        const response = await this.send('GET', '/api/title-group-tags/applied', { query: { tag_name: params.tag_name, username: params.username, title_group_name: params.title_group_name, content_type: params.content_type, user_applied_tags_after: params.user_applied_tags_after, user_applied_tags_before: params.user_applied_tags_before, exclude_title_group_creator: params.exclude_title_group_creator, page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
}
