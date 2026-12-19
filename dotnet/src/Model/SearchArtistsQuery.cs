namespace Arcadia.ApiClient;

public sealed record SearchArtistsQuery
{
    [JsonPropertyName("order_by_column")]
    public required ArtistSearchOrderByColumn OrderByColumn { get; init; }

    [JsonPropertyName("order_by_direction")]
    public required OrderByDirection OrderByDirection { get; init; }

    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("name")]
    public string? Name { get; init; }
}
