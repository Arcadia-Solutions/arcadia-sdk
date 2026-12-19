namespace Arcadia.ApiClient;

public sealed record StaffPmOverview
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLiteAvatar CreatedBy { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("last_message")]
    public required StaffPmMessageHierarchyLite LastMessage { get; init; }

    [JsonPropertyName("resolved")]
    public required bool Resolved { get; init; }

    [JsonPropertyName("subject")]
    public required string Subject { get; init; }
}
