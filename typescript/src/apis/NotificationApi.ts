import { BaseAPI } from '../runtime.js';
import type { GetNotificationCounts200Response, GetNotifications200Response, MarkTorrentDeletionsAsReadForm, NotificationKind } from '../models/index.js';

export class NotificationApi extends BaseAPI {
    async getNotificationCounts(init?: RequestInit): Promise<GetNotificationCounts200Response> {
        const response = await this.send('GET', '/api/notifications/counts', { }, init);
        return response.json();
    }
    async getNotifications(params: { include_read: boolean; }, init?: RequestInit): Promise<GetNotifications200Response> {
        const response = await this.send('GET', '/api/notifications', { query: { include_read: params.include_read }, }, init);
        return response.json();
    }
    async markAllNotificationsAsRead(params: { kind: NotificationKind; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/notifications/{kind}/read-all', { path: { kind: params.kind }, }, init);
    }
    async markHitAndRunNotificationAsRead(params: { torrent_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/notifications/hit-and-runs/{torrent_id}/read', { path: { torrent_id: params.torrent_id }, }, init);
    }
    async markReseedRequestNotificationsAsRead(params: { torrent_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/notifications/reseed-requests/{torrent_id}/read', { path: { torrent_id: params.torrent_id }, }, init);
    }
    async markTorrentDeletionNotificationsAsRead(params: { body: MarkTorrentDeletionsAsReadForm; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/notifications/torrent-deletions/read', { body: params.body, }, init);
    }
}
