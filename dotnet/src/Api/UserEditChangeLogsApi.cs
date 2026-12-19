namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task DeleteAllUserEditChangeLogsAsync(CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/user-edit-change-logs/all"), cancellationToken);

    public Task DeleteUserEditChangeLogAsync(long id, CancellationToken cancellationToken = default) =>
        SendWithoutResultAsync(new("DELETE", "/api/user-edit-change-logs")
        {
            Query =
            [
                ("id", id),
            ],
        }, cancellationToken);

    public Task<SearchUserEditChangeLogs200Response> SearchUserEditChangeLogsAsync(UserEditChangeLogSortByColumn sortByColumn, OrderByDirection sortByDirection, long page, long pageSize, int? userId = null, string? itemType = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchUserEditChangeLogs200Response>(new("GET", "/api/user-edit-change-logs")
        {
            Query =
            [
                ("sort_by_column", sortByColumn),
                ("sort_by_direction", sortByDirection),
                ("page", page),
                ("page_size", pageSize),
                ("user_id", userId),
                ("item_type", itemType),
            ],
        }, cancellationToken);
}
