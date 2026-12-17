import { BaseAPI } from '../runtime.js';
import type { CreateRelatedForumThread, SiteHighlightItemType } from '../models/index.js';

export class RelatedForumThreadsApi extends BaseAPI {
    async createRelatedForumThread(params: { body: CreateRelatedForumThread; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/related-forum-threads', { body: params.body, }, init);
    }
    async deleteRelatedForumThread(params: { item_type: SiteHighlightItemType; item_id: number; forum_thread_id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/related-forum-threads', { query: { item_type: params.item_type, item_id: params.item_id, forum_thread_id: params.forum_thread_id }, }, init);
    }
}
