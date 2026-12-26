namespace Arcadia.ApiClient;

public sealed record SearchUsersQuery
{
    [JsonPropertyName("hide_banned")]
    public required bool HideBanned { get; init; }

    [JsonPropertyName("order_by")]
    public required UserSearchOrderBy OrderBy { get; init; }

    [JsonPropertyName("order_by_direction")]
    public required OrderByDirection OrderByDirection { get; init; }

    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("permissions")]
    public List<UserPermission>? Permissions { get; init; }

    [JsonPropertyName("permissions_match")]
    public UserPermissionMatchMode? PermissionsMatch { get; init; }

    [JsonPropertyName("registered_after")]
    public DateTimeOffset? RegisteredAfter { get; init; }

    [JsonPropertyName("registered_before")]
    public DateTimeOffset? RegisteredBefore { get; init; }

    [JsonPropertyName("username")]
    public string? Username { get; init; }
}
