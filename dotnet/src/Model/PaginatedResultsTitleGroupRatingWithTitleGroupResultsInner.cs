namespace Arcadia.ApiClient;

/// <summary>A rating displayed outside of its title group.</summary>
public sealed record PaginatedResultsTitleGroupRatingWithTitleGroupResultsInner
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLite CreatedBy { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("rating")]
    public required int Rating { get; init; }

    [JsonPropertyName("title_group")]
    public required TitleGroupHierarchyLite TitleGroup { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }

    [JsonPropertyName("comment")]
    public string? Comment { get; init; }
}
