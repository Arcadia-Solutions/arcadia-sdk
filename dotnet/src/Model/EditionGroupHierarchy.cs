namespace Arcadia.ApiClient;

public sealed record EditionGroupHierarchy
{
    [JsonPropertyName("covers")]
    public required List<string> Covers { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("details")]
    public required EditionGroupDetails Details { get; init; }

    [JsonPropertyName("external_links")]
    public required List<string> ExternalLinks { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("release_date_only_year_known")]
    public required bool ReleaseDateOnlyYearKnown { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("torrents")]
    public required List<TorrentHierarchy> Torrents { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }

    [JsonPropertyName("description")]
    public string? Description { get; init; }

    [JsonPropertyName("distributor")]
    public string? Distributor { get; init; }

    [JsonPropertyName("name")]
    public string? Name { get; init; }

    [JsonPropertyName("release_date")]
    public required DateOnly? ReleaseDate { get; init; }

    [JsonPropertyName("source")]
    public Source? Source { get; init; }
}
