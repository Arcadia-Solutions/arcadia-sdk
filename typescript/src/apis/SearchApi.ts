import { BaseAPI } from '../runtime.js';
import type { ArtistSearchOrderByColumn, BookFormat, CollageSearchOrderByColumn, ContentType, ConversationSearchOrderByColumn, Language, OrderByDirection, SearchArtists200Response, SearchArtistsLite200Response, SearchCollages200Response, SearchCollagesLite200Response, SearchConversations200Response, SearchForum200Response, SearchForumPosts200Response, SearchSeries200Response, SearchSeriesLite200Response, SearchTitleGroupComments200Response, SearchTitleGroupInfo200Response, SearchTitleGroupRatings200Response, SearchTitleGroupRatingsSiteWide200Response, SearchTitleGroupTags200Response, SearchTitleGroupTagsLite200Response, SearchTorrentRequests200Response, SearchTorrents200Response, SearchUserTitleGroupComments200Response, SearchUserTorrentRequestComments200Response, SearchUsers200Response, SearchUsersLite200Response, SearchUsersQuery, SearchWikiArticles200Response, SeriesSearchOrderByColumn, Source, TitleGroupCategory, TitleGroupRatingSearchOrderByColumn, TitleGroupTagSearchOrderByColumn, TorrentRequestSearchOrderBy, TorrentSearchOrderByColumn, VideoResolution, WikiSearchOrderByColumn } from '../models/index.js';

export class SearchApi extends BaseAPI {
    async searchArtists(params: { page: number; page_size: number; order_by_column: ArtistSearchOrderByColumn; order_by_direction: OrderByDirection; name?: string | null; }, init?: RequestInit): Promise<SearchArtists200Response> {
        const response = await this.send('GET', '/api/search/artists', { query: { name: params.name, page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
    async searchArtistsLite(params: { name: string; }, init?: RequestInit): Promise<SearchArtistsLite200Response> {
        const response = await this.send('GET', '/api/search/artists/lite', { query: { name: params.name }, }, init);
        return response.json();
    }
    async searchCollages(params: { page: number; page_size: number; order_by_column: CollageSearchOrderByColumn; order_by_direction: OrderByDirection; name?: string | null; tags?: Array<string> | null; }, init?: RequestInit): Promise<SearchCollages200Response> {
        const response = await this.send('GET', '/api/search/collages', { query: { name: params.name, tags: params.tags, page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
    async searchCollagesLite(params: { name: string; results_amount: number; }, init?: RequestInit): Promise<SearchCollagesLite200Response> {
        const response = await this.send('GET', '/api/search/collages/lite', { query: { name: params.name, results_amount: params.results_amount }, }, init);
        return response.json();
    }
    async searchConversations(params: { search_titles_only: boolean; page: number; page_size: number; order_by_column: ConversationSearchOrderByColumn; order_by_direction: OrderByDirection; all_conversations: boolean; search_term?: string | null; user_id?: number | null; }, init?: RequestInit): Promise<SearchConversations200Response> {
        const response = await this.send('GET', '/api/search/conversations', { query: { search_term: params.search_term, search_titles_only: params.search_titles_only, page: params.page, page_size: params.page_size, user_id: params.user_id, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction, all_conversations: params.all_conversations }, }, init);
        return response.json();
    }
    async searchForum(params: { page: number; page_size: number; thread_name?: string | null; }, init?: RequestInit): Promise<SearchForum200Response> {
        const response = await this.send('GET', '/api/search/forum', { query: { thread_name: params.thread_name, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
    async searchForumPosts(params: { created_by_id: number; page: number; page_size: number; }, init?: RequestInit): Promise<SearchForumPosts200Response> {
        const response = await this.send('GET', '/api/search/forum/posts', { query: { created_by_id: params.created_by_id, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
    async searchSeries(params: { order_by_column: SeriesSearchOrderByColumn; order_by_direction: OrderByDirection; page: number; page_size: number; name?: string | null; tags?: Array<string> | null; }, init?: RequestInit): Promise<SearchSeries200Response> {
        const response = await this.send('GET', '/api/search/series', { query: { name: params.name, tags: params.tags, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
    async searchSeriesLite(params: { name: string; }, init?: RequestInit): Promise<SearchSeriesLite200Response> {
        const response = await this.send('GET', '/api/search/series/lite', { query: { name: params.name }, }, init);
        return response.json();
    }
    async searchTitleGroupComments(params: { page: number; page_size: number; content?: string | null; }, init?: RequestInit): Promise<SearchTitleGroupComments200Response> {
        const response = await this.send('GET', '/api/search/title-group-comments', { query: { content: params.content, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
    async searchTitleGroupInfo(params: { name: string; content_type?: ContentType | null; }, init?: RequestInit): Promise<SearchTitleGroupInfo200Response> {
        const response = await this.send('GET', '/api/search/title-groups/lite', { query: { name: params.name, content_type: params.content_type }, }, init);
        return response.json();
    }
    async searchTitleGroupRatings(params: { title_group_id: number; minimum_rating: number; maximum_rating: number; content: string; order_by_column: TitleGroupRatingSearchOrderByColumn; order_by_direction: OrderByDirection; page: number; page_size: number; }, init?: RequestInit): Promise<SearchTitleGroupRatings200Response> {
        const response = await this.send('GET', '/api/search/title-group-ratings/title-group', { query: { title_group_id: params.title_group_id, minimum_rating: params.minimum_rating, maximum_rating: params.maximum_rating, content: params.content, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
    async searchTitleGroupRatingsSiteWide(params: { minimum_rating: number; maximum_rating: number; order_by_column: TitleGroupRatingSearchOrderByColumn; order_by_direction: OrderByDirection; page: number; page_size: number; user_id?: number | null; content?: string | null; }, init?: RequestInit): Promise<SearchTitleGroupRatingsSiteWide200Response> {
        const response = await this.send('GET', '/api/search/title-group-ratings', { query: { user_id: params.user_id, minimum_rating: params.minimum_rating, maximum_rating: params.maximum_rating, content: params.content, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
    async searchTitleGroupTags(params: { name: string; show_deleted: boolean; page: number; page_size: number; order_by_column: TitleGroupTagSearchOrderByColumn; order_by_direction: OrderByDirection; }, init?: RequestInit): Promise<SearchTitleGroupTags200Response> {
        const response = await this.send('GET', '/api/search/title-group-tags', { query: { name: params.name, show_deleted: params.show_deleted, page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
    async searchTitleGroupTagsLite(params: { name: string; page: number; page_size: number; }, init?: RequestInit): Promise<SearchTitleGroupTagsLite200Response> {
        const response = await this.send('GET', '/api/search/title-group-tags/lite', { query: { name: params.name, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
    async searchTorrentRequests(params: { order_by: TorrentRequestSearchOrderBy; order_by_direction: OrderByDirection; include_filled: boolean; title_group_name?: string | null; tags?: Array<string> | null; page?: number | null; page_size?: number | null; }, init?: RequestInit): Promise<SearchTorrentRequests200Response> {
        const response = await this.send('GET', '/api/search/torrent-requests', { query: { title_group_name: params.title_group_name, tags: params.tags, order_by: params.order_by, order_by_direction: params.order_by_direction, include_filled: params.include_filled, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
    async searchTorrents(params: { title_group_include_empty_groups: boolean; page: number; page_size: number; order_by_column: TorrentSearchOrderByColumn; order_by_direction: OrderByDirection; title_group_name?: string; title_group_content_type?: Array<ContentType>; title_group_category?: Array<TitleGroupCategory>; title_group_tags?: string; edition_group_name?: string; edition_group_source?: Array<Source>; edition_group_book_format?: Array<BookFormat>; edition_group_isbn_13?: string; torrent_video_resolution?: Array<VideoResolution>; torrent_language?: Array<Language>; torrent_reported?: boolean; torrent_staff_checked?: boolean; torrent_trumpable?: boolean; torrent_created_by_id?: number; torrent_snatched_by_id?: number; torrent_created_by_username?: string; torrent_snatched_by_username?: string; torrent_hit_and_run_by_id?: number; artist_id?: number; collage_id?: number; series_id?: number; user_id_bookmarks?: number; order_by_public_rating_domain?: string; }, init?: RequestInit): Promise<SearchTorrents200Response> {
        const response = await this.send('GET', '/api/search/torrents/lite', { query: { title_group_name: params.title_group_name, title_group_content_type: params.title_group_content_type, title_group_category: params.title_group_category, title_group_tags: params.title_group_tags, title_group_include_empty_groups: params.title_group_include_empty_groups, edition_group_name: params.edition_group_name, edition_group_source: params.edition_group_source, edition_group_book_format: params.edition_group_book_format, edition_group_isbn_13: params.edition_group_isbn_13, torrent_video_resolution: params.torrent_video_resolution, torrent_language: params.torrent_language, torrent_reported: params.torrent_reported, torrent_staff_checked: params.torrent_staff_checked, torrent_trumpable: params.torrent_trumpable, torrent_created_by_id: params.torrent_created_by_id, torrent_snatched_by_id: params.torrent_snatched_by_id, torrent_created_by_username: params.torrent_created_by_username, torrent_snatched_by_username: params.torrent_snatched_by_username, torrent_hit_and_run_by_id: params.torrent_hit_and_run_by_id, artist_id: params.artist_id, collage_id: params.collage_id, series_id: params.series_id, user_id_bookmarks: params.user_id_bookmarks, page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction, order_by_public_rating_domain: params.order_by_public_rating_domain }, }, init);
        return response.json();
    }
    async searchUserTitleGroupComments(params: { created_by_id: number; page: number; page_size: number; }, init?: RequestInit): Promise<SearchUserTitleGroupComments200Response> {
        const response = await this.send('GET', '/api/search/title-group-comments/user', { query: { created_by_id: params.created_by_id, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
    async searchUserTorrentRequestComments(params: { created_by_id: number; page: number; page_size: number; }, init?: RequestInit): Promise<SearchUserTorrentRequestComments200Response> {
        const response = await this.send('GET', '/api/search/torrent-request-comments/user', { query: { created_by_id: params.created_by_id, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
    async searchUsers(params: { body: SearchUsersQuery; }, init?: RequestInit): Promise<SearchUsers200Response> {
        const response = await this.send('POST', '/api/search/users', { body: params.body, }, init);
        return response.json();
    }
    async searchUsersLite(params: { username: string; }, init?: RequestInit): Promise<SearchUsersLite200Response> {
        const response = await this.send('GET', '/api/search/users/lite', { query: { username: params.username }, }, init);
        return response.json();
    }
    async searchWikiArticles(params: { search_string: string; title_only: boolean; page: number; page_size: number; order_by_column: WikiSearchOrderByColumn; order_by_direction: OrderByDirection; }, init?: RequestInit): Promise<SearchWikiArticles200Response> {
        const response = await this.send('GET', '/api/search/wiki', { query: { search_string: params.search_string, title_only: params.title_only, page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
}
