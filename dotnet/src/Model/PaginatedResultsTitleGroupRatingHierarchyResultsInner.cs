namespace Arcadia.ApiClient;

public sealed record PaginatedResultsTitleGroupRatingHierarchyResultsInner
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLiteAvatar CreatedBy { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("rating")]
    public required int Rating { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }

    [JsonPropertyName("comment")]
    public string? Comment { get; init; }
}
