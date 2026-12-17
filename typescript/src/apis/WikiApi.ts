import { BaseAPI } from '../runtime.js';
import type { EditWikiArticle200Response, EditedWikiArticle, GetWikiArticle200Response, SimilarWikiArticlesLink, UserCreatedWikiArticle } from '../models/index.js';

export class WikiApi extends BaseAPI {
    async createWikiArticle(params: { body: UserCreatedWikiArticle; }, init?: RequestInit): Promise<EditWikiArticle200Response> {
        const response = await this.send('POST', '/api/wiki/articles', { body: params.body, }, init);
        return response.json();
    }
    async editWikiArticle(params: { body: EditedWikiArticle; }, init?: RequestInit): Promise<EditWikiArticle200Response> {
        const response = await this.send('PUT', '/api/wiki/articles', { body: params.body, }, init);
        return response.json();
    }
    async getWikiArticle(params: { id: number; }, init?: RequestInit): Promise<GetWikiArticle200Response> {
        const response = await this.send('GET', '/api/wiki/articles', { query: { id: params.id }, }, init);
        return response.json();
    }
    async linkSimilarWikiArticles(params: { body: SimilarWikiArticlesLink; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/wiki/articles/similar', { body: params.body, }, init);
    }
    async unlinkSimilarWikiArticles(params: { body: SimilarWikiArticlesLink; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/wiki/articles/similar', { body: params.body, }, init);
    }
}
