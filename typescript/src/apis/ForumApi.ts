import { BaseAPI } from '../runtime.js';
import type { CreateForumPoll201Response, CreateForumPollVote201Response, CreateForumThread200Response, EditForumCategory200Response, EditForumPost200Response, EditForumSubCategory200Response, EditForumThread200Response, EditedForumCategory, EditedForumPost, EditedForumSubCategory, EditedForumThread, ForumSubCategoryAllowedPoster, ForumSubCategoryThreadsOrderByColumn, GetForum200Response, GetForumCategory200Response, GetForumPostReactionUsers200Response, GetForumSubCategoryAllowedPosters200Response, GetForumSubCategoryThreads200Response, GetForumThread200Response, GetForumThreadPosts200Response, OrderByDirection, PinForumThread, ReorderForumCategories, ReorderForumSubCategories, UserCreatedForumCategory, UserCreatedForumPoll, UserCreatedForumPollVote, UserCreatedForumPost, UserCreatedForumPostReaction, UserCreatedForumSubCategory, UserCreatedForumThread } from '../models/index.js';

export class ForumApi extends BaseAPI {
    async addForumSubCategoryAllowedPoster(params: { body: ForumSubCategoryAllowedPoster; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/forum/sub-category/allowed-poster', { body: params.body, }, init);
    }
    async createForumCategory(params: { body: UserCreatedForumCategory; }, init?: RequestInit): Promise<EditForumCategory200Response> {
        const response = await this.send('POST', '/api/forum/category', { body: params.body, }, init);
        return response.json();
    }
    async createForumPoll(params: { body: UserCreatedForumPoll; }, init?: RequestInit): Promise<CreateForumPoll201Response> {
        const response = await this.send('POST', '/api/forum/poll', { body: params.body, }, init);
        return response.json();
    }
    async createForumPollVote(params: { body: UserCreatedForumPollVote; }, init?: RequestInit): Promise<CreateForumPollVote201Response> {
        const response = await this.send('POST', '/api/forum/poll/vote', { body: params.body, }, init);
        return response.json();
    }
    async createForumPost(params: { body: UserCreatedForumPost; }, init?: RequestInit): Promise<EditForumPost200Response> {
        const response = await this.send('POST', '/api/forum/post', { body: params.body, }, init);
        return response.json();
    }
    async createForumPostReaction(params: { body: UserCreatedForumPostReaction; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/forum/post/reaction', { body: params.body, }, init);
    }
    async createForumSubCategory(params: { body: UserCreatedForumSubCategory; }, init?: RequestInit): Promise<EditForumSubCategory200Response> {
        const response = await this.send('POST', '/api/forum/sub-category', { body: params.body, }, init);
        return response.json();
    }
    async createForumThread(params: { body: UserCreatedForumThread; }, init?: RequestInit): Promise<CreateForumThread200Response> {
        const response = await this.send('POST', '/api/forum/thread', { body: params.body, }, init);
        return response.json();
    }
    async deleteForumCategory(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/forum/category', { query: { id: params.id }, }, init);
    }
    async deleteForumPost(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/forum/post', { query: { id: params.id }, }, init);
    }
    async deleteForumPostReaction(params: { forum_post_id: number; emoji_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/forum/post/reaction', { query: { forum_post_id: params.forum_post_id, emoji_id: params.emoji_id }, }, init);
    }
    async deleteForumSubCategory(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/forum/sub-category', { query: { id: params.id }, }, init);
    }
    async deleteForumThread(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/forum/thread', { query: { id: params.id }, }, init);
    }
    async editForumCategory(params: { body: EditedForumCategory; }, init?: RequestInit): Promise<EditForumCategory200Response> {
        const response = await this.send('PUT', '/api/forum/category', { body: params.body, }, init);
        return response.json();
    }
    async editForumPost(params: { body: EditedForumPost; }, init?: RequestInit): Promise<EditForumPost200Response> {
        const response = await this.send('PUT', '/api/forum/post', { body: params.body, }, init);
        return response.json();
    }
    async editForumSubCategory(params: { body: EditedForumSubCategory; }, init?: RequestInit): Promise<EditForumSubCategory200Response> {
        const response = await this.send('PUT', '/api/forum/sub-category', { body: params.body, }, init);
        return response.json();
    }
    async editForumThread(params: { body: EditedForumThread; }, init?: RequestInit): Promise<EditForumThread200Response> {
        const response = await this.send('PUT', '/api/forum/thread', { body: params.body, }, init);
        return response.json();
    }
    async getForum(init?: RequestInit): Promise<GetForum200Response> {
        const response = await this.send('GET', '/api/forum', { }, init);
        return response.json();
    }
    async getForumCategory(params: { id: number; }, init?: RequestInit): Promise<GetForumCategory200Response> {
        const response = await this.send('GET', '/api/forum/category', { query: { id: params.id }, }, init);
        return response.json();
    }
    async getForumPostReactionUsers(params: { forum_post_id: number; }, init?: RequestInit): Promise<GetForumPostReactionUsers200Response> {
        const response = await this.send('GET', '/api/forum/post/reaction/users', { query: { forum_post_id: params.forum_post_id }, }, init);
        return response.json();
    }
    async getForumSubCategoryAllowedPosters(params: { forum_sub_category_id: number; }, init?: RequestInit): Promise<GetForumSubCategoryAllowedPosters200Response> {
        const response = await this.send('GET', '/api/forum/sub-category/allowed-poster', { query: { forum_sub_category_id: params.forum_sub_category_id }, }, init);
        return response.json();
    }
    async getForumSubCategoryThreads(params: { id: number; page: number; page_size: number; order_by_column?: ForumSubCategoryThreadsOrderByColumn | null; order_by_direction?: OrderByDirection; }, init?: RequestInit): Promise<GetForumSubCategoryThreads200Response> {
        const response = await this.send('GET', '/api/forum/sub-category', { query: { id: params.id, page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
    async getForumThread(params: { id: number; }, init?: RequestInit): Promise<GetForumThread200Response> {
        const response = await this.send('GET', '/api/forum/thread', { query: { id: params.id }, }, init);
        return response.json();
    }
    async getForumThreadPosts(params: { thread_id: number; page_size: number; page?: number | null; post_id?: number | null; }, init?: RequestInit): Promise<GetForumThreadPosts200Response> {
        const response = await this.send('GET', '/api/forum/thread/posts', { query: { thread_id: params.thread_id, page: params.page, page_size: params.page_size, post_id: params.post_id }, }, init);
        return response.json();
    }
    async pinForumThread(params: { body: PinForumThread; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/forum/thread/pin', { body: params.body, }, init);
    }
    async removeForumSubCategoryAllowedPoster(params: { body: ForumSubCategoryAllowedPoster; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/forum/sub-category/allowed-poster', { body: params.body, }, init);
    }
    async reorderForumCategories(params: { body: ReorderForumCategories; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/forum/category/reorder', { body: params.body, }, init);
    }
    async reorderForumSubCategories(params: { body: ReorderForumSubCategories; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/forum/sub-category/reorder', { body: params.body, }, init);
    }
}
