namespace Arcadia.ApiClient;

/// <summary>A gift to send to every user matching the search filter. The amounts are what each of them receives.</summary>
public sealed record MassGiftRequest
{
    [JsonPropertyName("hide_banned")]
    public required bool HideBanned { get; init; }

    [JsonPropertyName("bonus_points")]
    public required long BonusPoints { get; init; }

    [JsonPropertyName("freeleech_tokens")]
    public required int FreeleechTokens { get; init; }

    [JsonPropertyName("message")]
    public required string Message { get; init; }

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
