namespace Arcadia.ApiClient;

/// <summary>A private message to send to every user matching the search filter.</summary>
public sealed record MassMessageRequest
{
    [JsonPropertyName("hide_banned")]
    public required bool HideBanned { get; init; }

    [JsonPropertyName("message")]
    public required string Message { get; init; }

    [JsonPropertyName("subject")]
    public required string Subject { get; init; }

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
