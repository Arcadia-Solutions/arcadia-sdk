import { BaseAPI } from '../runtime.js';
import type { BuyFreeleechTokensRequest, BuyUploadRequest, GetShopPricing200Response } from '../models/index.js';

export class ShopApi extends BaseAPI {
    async buyFreeleechTokens(params: { body: BuyFreeleechTokensRequest; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/shop/buy-freeleech-tokens', { body: params.body, }, init);
    }
    async buyPromotion(init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/shop/buy-promotion', { }, init);
    }
    async buyUpload(params: { body: BuyUploadRequest; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/shop/buy-upload', { body: params.body, }, init);
    }
    async getShopPricing(init?: RequestInit): Promise<GetShopPricing200Response> {
        const response = await this.send('GET', '/api/shop/pricing', { }, init);
        return response.json();
    }
}
