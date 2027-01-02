import { BaseAPI } from '../runtime.js';
import type { ForumStatsGroupBy, ForumStatsMetric, GetForumStats200Response, GetTorrentStats200Response, GetUserStats200Response, StatsInterval, TorrentStatsGroupBy } from '../models/index.js';

export class StatsApi extends BaseAPI {
    async getForumStats(params: { from: string; to: string; interval: StatsInterval; group_by: ForumStatsGroupBy; metric: ForumStatsMetric; }, init?: RequestInit): Promise<GetForumStats200Response> {
        const response = await this.send('GET', '/api/stats/forum', { query: { from: params.from, to: params.to, interval: params.interval, group_by: params.group_by, metric: params.metric }, }, init);
        return response.json();
    }
    /** Only returns the deleted torrents and the title groups per release year when no grouping is selected */
    async getTorrentStats(params: { from: string; to: string; interval: StatsInterval; group_by: TorrentStatsGroupBy; }, init?: RequestInit): Promise<GetTorrentStats200Response> {
        const response = await this.send('GET', '/api/stats/torrents', { query: { from: params.from, to: params.to, interval: params.interval, group_by: params.group_by }, }, init);
        return response.json();
    }
    async getUserStats(params: { from: string; to: string; interval: StatsInterval; }, init?: RequestInit): Promise<GetUserStats200Response> {
        const response = await this.send('GET', '/api/stats/users', { query: { from: params.from, to: params.to, interval: params.interval }, }, init);
        return response.json();
    }
}
