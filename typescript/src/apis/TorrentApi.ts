import { BaseAPI } from '../runtime.js';
import type { AudioBitrateSampling, AudioCodec, CreateTorrentReport200Response, EditTorrent200Response, EditTorrentUpDownFactors, EditedTorrent, GetTopTitleGroups200Response, GetTorrentActivities200Response, GetTorrentPeers200Response, GetTorrentTitleGroupId200Response, GetUploadInformation200Response, MoveTorrentToEditionGroup, OrderByDirection, SetTorrentStaffChecked, TagMatchMode, TopPeriod, TorrentActivityOfTorrentOrderByColumn, TorrentToDelete, UserCreatedTorrentReport, VideoCodec, VideoResolution } from '../models/index.js';

export class TorrentApi extends BaseAPI {
    async createTorrent(params: { bonus_points_snatch_cost: number; container: string; edition_group_id: number; extras: string; features: string; languages: string; logs: Array<string>; release_name: string; subtitle_languages: string; torrent_file: Blob; uploaded_as_anonymous: boolean; audio_bitrate?: number | null; audio_bitrate_sampling?: AudioBitrateSampling | null; audio_channels?: string | null; audio_codec?: AudioCodec | null; description?: string | null; duration?: number | null; extra_text?: string | null; mediainfo?: string | null; release_group?: string | null; trumpable?: string | null; version?: string | null; video_codec?: VideoCodec | null; video_resolution?: VideoResolution | null; video_resolution_other_x?: number | null; video_resolution_other_y?: number | null; }, init?: RequestInit): Promise<EditTorrent200Response> {
        const response = await this.send('POST', '/api/torrents', { form: { audio_bitrate: params.audio_bitrate, audio_bitrate_sampling: params.audio_bitrate_sampling, audio_channels: params.audio_channels, audio_codec: params.audio_codec, bonus_points_snatch_cost: params.bonus_points_snatch_cost, container: params.container, description: params.description, duration: params.duration, edition_group_id: params.edition_group_id, extra_text: params.extra_text, extras: params.extras, features: params.features, languages: params.languages, logs: params.logs, mediainfo: params.mediainfo, release_group: params.release_group, release_name: params.release_name, subtitle_languages: params.subtitle_languages, torrent_file: params.torrent_file, trumpable: params.trumpable, uploaded_as_anonymous: params.uploaded_as_anonymous, version: params.version, video_codec: params.video_codec, video_resolution: params.video_resolution, video_resolution_other_x: params.video_resolution_other_x, video_resolution_other_y: params.video_resolution_other_y }, }, init);
        return response.json();
    }
    async createTorrentReport(params: { body: UserCreatedTorrentReport; }, init?: RequestInit): Promise<CreateTorrentReport200Response> {
        const response = await this.send('POST', '/api/torrents/reports', { body: params.body, }, init);
        return response.json();
    }
    async deleteTorrent(params: { body: TorrentToDelete; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/torrents', { body: params.body, }, init);
    }
    async deleteTorrentReport(params: { torrent_report_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/torrents/reports', { query: { torrent_report_id: params.torrent_report_id }, }, init);
    }
    async downloadTorrentFile(params: { id: number; }, init?: RequestInit): Promise<Response> {
        return this.send('GET', '/api/torrents', { query: { id: params.id }, }, init);
    }
    async editTorrent(params: { body: EditedTorrent; }, init?: RequestInit): Promise<EditTorrent200Response> {
        const response = await this.send('PUT', '/api/torrents', { body: params.body, }, init);
        return response.json();
    }
    async editTorrentFactors(params: { body: EditTorrentUpDownFactors; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/torrents/up-down-factors', { body: params.body, }, init);
    }
    /** The title groups whose torrents were snatched the most in the period, cached when they are not filtered by tags */
    async getTopTitleGroups(params: { period: TopPeriod; tag_match_mode: TagMatchMode; tags?: Array<string>; }, init?: RequestInit): Promise<GetTopTitleGroups200Response> {
        const response = await this.send('GET', '/api/torrents/top', { query: { period: params.period, tags: params.tags, tag_match_mode: params.tag_match_mode }, }, init);
        return response.json();
    }
    /** The title groups whose torrents were snatched the most between the two dates */
    async getTopTitleGroupsOfCustomPeriod(params: { from: string; to: string; tag_match_mode: TagMatchMode; tags?: Array<string>; }, init?: RequestInit): Promise<GetTopTitleGroups200Response> {
        const response = await this.send('GET', '/api/torrents/top/custom-period', { query: { from: params.from, to: params.to, tags: params.tags, tag_match_mode: params.tag_match_mode }, }, init);
        return response.json();
    }
    /** The activities of every user on the torrent */
    async getTorrentActivities(params: { torrent_id: number; page: number; page_size: number; order_by_column: TorrentActivityOfTorrentOrderByColumn; order_by_direction: OrderByDirection; }, init?: RequestInit): Promise<GetTorrentActivities200Response> {
        const response = await this.send('GET', '/api/torrents/activities', { query: { torrent_id: params.torrent_id, page: params.page, page_size: params.page_size, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction }, }, init);
        return response.json();
    }
    async getTorrentPeers(params: { torrent_id: number; }, init?: RequestInit): Promise<GetTorrentPeers200Response> {
        const response = await this.send('GET', '/api/torrents/peers', { query: { torrent_id: params.torrent_id }, }, init);
        return response.json();
    }
    async getTorrentTitleGroupId(params: { torrent_id: number; }, init?: RequestInit): Promise<GetTorrentTitleGroupId200Response> {
        const response = await this.send('GET', '/api/torrents/title-group-id', { query: { torrent_id: params.torrent_id }, }, init);
        return response.json();
    }
    async getUploadInformation(init?: RequestInit): Promise<GetUploadInformation200Response> {
        const response = await this.send('GET', '/api/torrents/upload-info', { }, init);
        return response.json();
    }
    async moveTorrentToEditionGroup(params: { body: MoveTorrentToEditionGroup; }, init?: RequestInit): Promise<EditTorrent200Response> {
        const response = await this.send('PUT', '/api/torrents/move-to-edition-group', { body: params.body, }, init);
        return response.json();
    }
    async requestReseed(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/torrents/{id}/reseed-request', { path: { id: params.id }, }, init);
    }
    async setTorrentStaffChecked(params: { body: SetTorrentStaffChecked; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/torrents/staff-checked', { body: params.body, }, init);
    }
}
