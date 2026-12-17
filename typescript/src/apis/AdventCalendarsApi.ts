import { BaseAPI } from '../runtime.js';
import type { AdventCalendarDoorOpenerOrderByColumn, AdventCalendarDoorOpeningAttempt, CreateAdventCalendar200Response, GetAdventCalendarDoorStats200Response, GetPublishedAdventCalendar200Response, ListAdventCalendars200Response, OpenAdventCalendarDoor200Response, OrderByDirection, UserCreatedAdventCalendar } from '../models/index.js';

export class AdventCalendarsApi extends BaseAPI {
    async createAdventCalendar(params: { body: UserCreatedAdventCalendar; }, init?: RequestInit): Promise<CreateAdventCalendar200Response> {
        const response = await this.send('POST', '/api/advent-calendars', { body: params.body, }, init);
        return response.json();
    }
    async deleteAdventCalendar(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/advent-calendars/{id}', { path: { id: params.id }, }, init);
    }
    async editAdventCalendar(params: { id: number; body: UserCreatedAdventCalendar; }, init?: RequestInit): Promise<CreateAdventCalendar200Response> {
        const response = await this.send('PUT', '/api/advent-calendars/{id}', { path: { id: params.id }, body: params.body, }, init);
        return response.json();
    }
    async getAdventCalendar(params: { id: number; }, init?: RequestInit): Promise<CreateAdventCalendar200Response> {
        const response = await this.send('GET', '/api/advent-calendars/{id}', { path: { id: params.id }, }, init);
        return response.json();
    }
    async getAdventCalendarDoorStats(params: { door_id: number; username: string; order_by_column: AdventCalendarDoorOpenerOrderByColumn; order_by_direction: OrderByDirection; page: number; page_size: number; }, init?: RequestInit): Promise<GetAdventCalendarDoorStats200Response> {
        const response = await this.send('GET', '/api/advent-calendars/doors/{door_id}/stats', { path: { door_id: params.door_id }, query: { username: params.username, order_by_column: params.order_by_column, order_by_direction: params.order_by_direction, page: params.page, page_size: params.page_size }, }, init);
        return response.json();
    }
    async getPublishedAdventCalendar(init?: RequestInit): Promise<GetPublishedAdventCalendar200Response> {
        const response = await this.send('GET', '/api/advent-calendars/published', { }, init);
        return response.json();
    }
    async listAdventCalendars(init?: RequestInit): Promise<ListAdventCalendars200Response> {
        const response = await this.send('GET', '/api/advent-calendars', { }, init);
        return response.json();
    }
    async openAdventCalendarDoor(params: { door_id: number; body: AdventCalendarDoorOpeningAttempt; }, init?: RequestInit): Promise<OpenAdventCalendarDoor200Response> {
        const response = await this.send('POST', '/api/advent-calendars/doors/{door_id}/open', { path: { door_id: params.door_id }, body: params.body, }, init);
        return response.json();
    }
    async resetOwnAdventCalendarProgress(params: { id: number; }, init?: RequestInit): Promise<void> {
        await this.send('DELETE', '/api/advent-calendars/{id}/progress', { path: { id: params.id }, }, init);
    }
}
