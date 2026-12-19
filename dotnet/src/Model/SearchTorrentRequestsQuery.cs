namespace Arcadia.ApiClient;

public sealed record SearchTorrentRequestsQuery
{
    [JsonPropertyName("include_filled")]
    public required bool IncludeFilled { get; init; }

    [JsonPropertyName("order_by")]
    public required TorrentRequestSearchOrderBy OrderBy { get; init; }

    [JsonPropertyName("order_by_direction")]
    public required OrderByDirection OrderByDirection { get; init; }

    [JsonPropertyName("page")]
    public long? Page { get; init; }

    [JsonPropertyName("page_size")]
    public long? PageSize { get; init; }

    [JsonPropertyName("tags")]
    public List<string>? Tags { get; init; }

    [JsonPropertyName("title_group_name")]
    public string? TitleGroupName { get; init; }
}
