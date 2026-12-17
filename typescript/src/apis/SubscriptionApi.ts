import { BaseAPI } from '../runtime.js';
import type { GetArtistTitleGroupsSubscriptions200Response, GetCollageSubscriptions200Response, GetForumSubCategoryThreadsSubscriptions200Response, GetForumThreadPostsSubscriptions200Response, GetTitleGroupCommentsSubscriptions200Response, OrderByDirection, SearchTorrentRequests200Response, SubscriptionOrderByColumn } from '../models/index.js';

export class SubscriptionApi extends BaseAPI {
    async createArtistTitleGroupsSubscription(params: { artist_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/subscriptions/artist-title-groups', { query: { artist_id: params.artist_id }, }, init);
    }
    async createCollageSubscription(params: { collage_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/subscriptions/collages', { query: { collage_id: params.collage_id }, }, init);
    }
    async createForumSubCategoryThreadsSubscription(params: { forum_sub_category_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/subscriptions/forum-sub-category-threads', { query: { forum_sub_category_id: params.forum_sub_category_id }, }, init);
    }
    async createForumThreadPostsSubscription(params: { thread_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/subscriptions/forum-thread-posts', { query: { thread_id: params.thread_id }, }, init);
    }
    async createTitleGroupCommentsSubscription(params: { title_group_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/subscriptions/title-group-comments', { query: { title_group_id: params.title_group_id }, }, init);
    }
    async createTitleGroupTorrentsSubscription(params: { title_group_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/subscriptions/title-group-torrents', { query: { title_group_id: params.title_group_id }, }, init);
    }
    async createTorrentRequestCommentsSubscription(params: { torrent_request_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/subscriptions/torrent-request-comments', { query: { torrent_request_id: params.torrent_request_id }, }, init);
    }
    async getArtistTitleGroupsSubscriptions(params: { page: number; page_size: number; order_by_column: SubscriptionOrderByColumn; order_by_direction: OrderByDirection; }, init?: RequestInit): Promise<GetArtistTitleGroupsSubscriptions200Response> {
        const response = await this.send('GET', '/api/subscriptions/artist-title-groups', { query: { page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
    async getCollageSubscriptions(params: { page: number; page_size: number; order_by_column: SubscriptionOrderByColumn; order_by_direction: OrderByDirection; }, init?: RequestInit): Promise<GetCollageSubscriptions200Response> {
        const response = await this.send('GET', '/api/subscriptions/collages', { query: { page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
    async getForumSubCategoryThreadsSubscriptions(params: { page: number; page_size: number; order_by_column: SubscriptionOrderByColumn; order_by_direction: OrderByDirection; }, init?: RequestInit): Promise<GetForumSubCategoryThreadsSubscriptions200Response> {
        const response = await this.send('GET', '/api/subscriptions/forum-sub-category-threads', { query: { page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
    async getForumThreadPostsSubscriptions(params: { page: number; page_size: number; order_by_column: SubscriptionOrderByColumn; order_by_direction: OrderByDirection; }, init?: RequestInit): Promise<GetForumThreadPostsSubscriptions200Response> {
        const response = await this.send('GET', '/api/subscriptions/forum-thread-posts', { query: { page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
    async getTitleGroupCommentsSubscriptions(params: { page: number; page_size: number; order_by_column: SubscriptionOrderByColumn; order_by_direction: OrderByDirection; }, init?: RequestInit): Promise<GetTitleGroupCommentsSubscriptions200Response> {
        const response = await this.send('GET', '/api/subscriptions/title-group-comments', { query: { page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
    async getTitleGroupTorrentsSubscriptions(params: { page: number; page_size: number; order_by_column: SubscriptionOrderByColumn; order_by_direction: OrderByDirection; }, init?: RequestInit): Promise<GetTitleGroupCommentsSubscriptions200Response> {
        const response = await this.send('GET', '/api/subscriptions/title-group-torrents', { query: { page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
    async getTorrentRequestCommentsSubscriptions(params: { page: number; page_size: number; order_by_column: SubscriptionOrderByColumn; order_by_direction: OrderByDirection; }, init?: RequestInit): Promise<SearchTorrentRequests200Response> {
        const response = await this.send('GET', '/api/subscriptions/torrent-request-comments', { query: { page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
    async removeArtistTitleGroupsSubscription(params: { artist_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/subscriptions/artist-title-groups', { query: { artist_id: params.artist_id }, }, init);
    }
    async removeCollageSubscription(params: { collage_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/subscriptions/collages', { query: { collage_id: params.collage_id }, }, init);
    }
    async removeForumSubCategoryThreadsSubscription(params: { forum_sub_category_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/subscriptions/forum-sub-category-threads', { query: { forum_sub_category_id: params.forum_sub_category_id }, }, init);
    }
    async removeForumThreadPostsSubscription(params: { thread_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/subscriptions/forum-thread-posts', { query: { thread_id: params.thread_id }, }, init);
    }
    async removeTitleGroupCommentsSubscription(params: { title_group_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/subscriptions/title-group-comments', { query: { title_group_id: params.title_group_id }, }, init);
    }
    async removeTitleGroupTorrentsSubscription(params: { title_group_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/subscriptions/title-group-torrents', { query: { title_group_id: params.title_group_id }, }, init);
    }
    async removeTorrentRequestCommentsSubscription(params: { torrent_request_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/subscriptions/torrent-request-comments', { query: { torrent_request_id: params.torrent_request_id }, }, init);
    }
}
