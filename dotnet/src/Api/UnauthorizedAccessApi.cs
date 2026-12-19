namespace Arcadia.ApiClient;

public sealed partial class ArcadiaClient
{
    public Task<SearchUnauthorizedAccessLogs200Response> SearchUnauthorizedAccessLogsAsync(string fromDate, string toDate, UnauthorizedAccessSortByColumn sortByColumn, OrderByDirection sortByDirection, long page, long pageSize, int? userId = null, UserPermission? permission = null, CancellationToken cancellationToken = default) =>
        SendJsonAsync<SearchUnauthorizedAccessLogs200Response>(new("GET", "/api/unauthorized-access")
        {
            Query =
            [
                ("from_date", fromDate),
                ("to_date", toDate),
                ("sort_by_column", sortByColumn),
                ("sort_by_direction", sortByDirection),
                ("page", page),
                ("page_size", pageSize),
                ("user_id", userId),
                ("permission", permission),
            ],
        }, cancellationToken);
}
