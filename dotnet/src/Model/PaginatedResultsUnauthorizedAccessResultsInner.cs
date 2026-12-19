namespace Arcadia.ApiClient;

public sealed record PaginatedResultsUnauthorizedAccessResultsInner
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("missing_permission")]
    public required UserPermission MissingPermission { get; init; }

    [JsonPropertyName("path")]
    public required string Path { get; init; }

    [JsonPropertyName("user")]
    public required UserLiteAvatar User { get; init; }
}
