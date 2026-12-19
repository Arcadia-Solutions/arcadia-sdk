namespace Arcadia.ApiClient;

public sealed record StaffPmHierarchy
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLiteAvatar CreatedBy { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("messages")]
    public required List<StaffPmMessageHierarchy> Messages { get; init; }

    [JsonPropertyName("resolved")]
    public required bool Resolved { get; init; }

    [JsonPropertyName("subject")]
    public required string Subject { get; init; }
}
