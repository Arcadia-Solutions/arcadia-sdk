namespace Arcadia.ApiClient;

/// <summary>The criteria selecting users, shared by the user search and the actions applied to every user matching it.</summary>
public sealed record UserSearchFilter
{
    [JsonPropertyName("hide_banned")]
    public required bool HideBanned { get; init; }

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
