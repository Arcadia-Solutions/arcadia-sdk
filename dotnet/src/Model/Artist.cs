namespace Arcadia.ApiClient;

public sealed record Artist
{
    [JsonPropertyName("aliases")]
    public required List<string> Aliases { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("edition_groups_amount")]
    public required int EditionGroupsAmount { get; init; }

    [JsonPropertyName("external_links")]
    public required List<string> ExternalLinks { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("leechers_amount")]
    public required int LeechersAmount { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("pictures")]
    public required List<string> Pictures { get; init; }

    [JsonPropertyName("seeders_amount")]
    public required int SeedersAmount { get; init; }

    [JsonPropertyName("snatches_amount")]
    public required int SnatchesAmount { get; init; }

    [JsonPropertyName("title_groups_amount")]
    public required int TitleGroupsAmount { get; init; }

    [JsonPropertyName("torrents_amount")]
    public required int TorrentsAmount { get; init; }

    [JsonPropertyName("total_size")]
    public required long TotalSize { get; init; }
}
