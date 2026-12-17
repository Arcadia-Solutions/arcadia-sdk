import { BaseAPI } from '../runtime.js';
import type { UploadImage200Response } from '../models/index.js';

export class ImageHostApi extends BaseAPI {
    async uploadImage(params: { image: Blob; }, init?: RequestInit): Promise<UploadImage200Response> {
        const response = await this.send('POST', '/api/image-host/upload', { form: { image: params.image }, }, init);
        return response.json();
    }
}
