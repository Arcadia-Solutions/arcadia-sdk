import { BaseAPI } from '../runtime.js';
import type { EditEmoji200Response, EmojiEnabledUpdate, GetEmojis200Response, GetEmojisUsage200Response, ReorderEmojis } from '../models/index.js';

export class EmojisApi extends BaseAPI {
    async createEmoji(params: { name: string; image?: Blob | null; unicode_character?: string | null; }, init?: RequestInit): Promise<EditEmoji200Response> {
        const response = await this.send('POST', '/api/emojis', { form: { image: params.image, name: params.name, unicode_character: params.unicode_character }, }, init);
        return response.json();
    }
    async deleteEmoji(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/emojis', { query: { id: params.id }, }, init);
    }
    async editEmoji(params: { id: number; name: string; image?: Blob | null; unicode_character?: string | null; }, init?: RequestInit): Promise<EditEmoji200Response> {
        const response = await this.send('PUT', '/api/emojis', { form: { id: params.id, image: params.image, name: params.name, unicode_character: params.unicode_character }, }, init);
        return response.json();
    }
    async getEmojiImage(params: { emoji_id: number; }, init?: RequestInit): Promise<Response> {
        return this.send('GET', '/api/emojis/{emoji_id}/image', { path: { emoji_id: params.emoji_id }, }, init);
    }
    async getEmojis(init?: RequestInit): Promise<GetEmojis200Response> {
        const response = await this.send('GET', '/api/emojis', { }, init);
        return response.json();
    }
    async getEmojisUsage(init?: RequestInit): Promise<GetEmojisUsage200Response> {
        const response = await this.send('GET', '/api/emojis/usage', { }, init);
        return response.json();
    }
    async reorderEmojis(params: { body: ReorderEmojis; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/emojis/reorder', { body: params.body, }, init);
    }
    async setEmojiEnabled(params: { body: EmojiEnabledUpdate; }, init?: RequestInit): Promise<void> {
        await this.send('PUT', '/api/emojis/enabled', { body: params.body, }, init);
    }
}
