namespace Arcadia.ApiClient;

public sealed record UserCreatedUserWarning
{
    [JsonPropertyName("ban")]
    public required bool Ban { get; init; }

    [JsonPropertyName("reason")]
    public required string Reason { get; init; }

    [JsonPropertyName("user_id")]
    public required int UserId { get; init; }

    [JsonPropertyName("expires_at")]
    public DateTimeOffset? ExpiresAt { get; init; }
}
