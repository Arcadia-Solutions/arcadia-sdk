namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<CreateAdventCalendar200Response> CreateAdventCalendarAsync(UserCreatedAdventCalendar userCreatedAdventCalendar, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateAdventCalendar200Response>(new("POST", "/api/advent-calendars")
        {
            Body = userCreatedAdventCalendar,
        }, cancellationToken);

    public Task DeleteAdventCalendarAsync(int id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/advent-calendars/{id}")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<CreateAdventCalendar200Response> EditAdventCalendarAsync(int id, UserCreatedAdventCalendar userCreatedAdventCalendar, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateAdventCalendar200Response>(new("PUT", "/api/advent-calendars/{id}")
        {
            PathParameters = [("id", id)],
            Body = userCreatedAdventCalendar,
        }, cancellationToken);

    public Task<CreateAdventCalendar200Response> GetAdventCalendarAsync(int id, CancellationToken cancellationToken = default) =>
        SendJsonAsync<CreateAdventCalendar200Response>(new("GET", "/api/advent-calendars/{id}")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);

    public Task<GetAdventCalendarDoorStats200Response> GetAdventCalendarDoorStatsAsync(int doorId, string username, AdventCalendarDoorOpenerOrderByColumn orderByColumn, OrderByDirection orderByDirection, int page, int pageSize, CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetAdventCalendarDoorStats200Response>(new("GET", "/api/advent-calendars/doors/{door_id}/stats")
        {
            PathParameters = [("door_id", doorId)],
            Query =
            [
                ("username", username),
                ("order_by_column", orderByColumn),
                ("order_by_direction", orderByDirection),
                ("page", page),
                ("page_size", pageSize),
            ],
        }, cancellationToken);

    public Task<GetPublishedAdventCalendar200Response> GetPublishedAdventCalendarAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<GetPublishedAdventCalendar200Response>(new("GET", "/api/advent-calendars/published"), cancellationToken);

    public Task<ListAdventCalendars200Response> ListAdventCalendarsAsync(CancellationToken cancellationToken = default) =>
        SendJsonAsync<ListAdventCalendars200Response>(new("GET", "/api/advent-calendars"), cancellationToken);

    public Task<OpenAdventCalendarDoor200Response> OpenAdventCalendarDoorAsync(int doorId, AdventCalendarDoorOpeningAttempt adventCalendarDoorOpeningAttempt, CancellationToken cancellationToken = default) =>
        SendJsonAsync<OpenAdventCalendarDoor200Response>(new("POST", "/api/advent-calendars/doors/{door_id}/open")
        {
            PathParameters = [("door_id", doorId)],
            Body = adventCalendarDoorOpeningAttempt,
        }, cancellationToken);

    public Task ResetOwnAdventCalendarProgressAsync(int id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/advent-calendars/{id}/progress")
        {
            PathParameters = [("id", id)],
        }, cancellationToken);
}
