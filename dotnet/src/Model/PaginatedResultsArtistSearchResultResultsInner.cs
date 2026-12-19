namespace Arcadia.ApiClient;

public sealed record PaginatedResultsArtistSearchResultResultsInner
{
    [JsonPropertyName("aliases")]
    public required List<string> Aliases { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("pictures")]
    public required List<string> Pictures { get; init; }

    [JsonPropertyName("title_groups_amount")]
    public required int TitleGroupsAmount { get; init; }
}
