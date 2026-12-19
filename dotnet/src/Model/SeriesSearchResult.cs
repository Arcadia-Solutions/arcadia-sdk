namespace Arcadia.ApiClient;

public sealed record SeriesSearchResult
{
    [JsonPropertyName("covers")]
    public required List<string> Covers { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("tags")]
    public required List<string> Tags { get; init; }

    [JsonPropertyName("title_groups_amount")]
    public required long TitleGroupsAmount { get; init; }

    [JsonPropertyName("banners")]
    public List<string>? Banners { get; init; }
}
