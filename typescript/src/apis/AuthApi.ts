import { BaseAPI } from '../runtime.js';
import type { IRCAuthCallback200Response, IrcAuthRequest, Login, Login200Response, RefreshToken, Register, Register201Response, UserConfirmedEmail, UserRequestedPasswordReset, UserResetPassword } from '../models/index.js';

export class AuthApi extends BaseAPI {
    async confirmEmail(params: { body: UserConfirmedEmail; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/auth/confirm-email', { body: params.body, }, init);
    }
    async iRCAuthCallback(params: { body: IrcAuthRequest; }, init?: RequestInit): Promise<IRCAuthCallback200Response> {
        const response = await this.send('POST', '/api/auth/irc', { body: params.body, }, init);
        return response.json();
    }
    async login(params: { body: Login; }, init?: RequestInit): Promise<Login200Response> {
        const response = await this.send('POST', '/api/auth/login', { body: params.body, }, init);
        return response.json();
    }
    async logout(init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/auth/logout', { }, init);
    }
    async refreshToken(params: { body: RefreshToken; }, init?: RequestInit): Promise<Login200Response> {
        const response = await this.send('POST', '/api/auth/refresh-token', { body: params.body, }, init);
        return response.json();
    }
    async register(params: { body: Register; }, init?: RequestInit): Promise<Register201Response> {
        const response = await this.send('POST', '/api/auth/register', { body: params.body, }, init);
        return response.json();
    }
    async requestPasswordReset(params: { body: UserRequestedPasswordReset; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/auth/request-password-reset', { body: params.body, }, init);
    }
    async resetPassword(params: { body: UserResetPassword; }, init?: RequestInit): Promise<void> {
        await this.send('POST', '/api/auth/reset-password', { body: params.body, }, init);
    }
}
