namespace Arcadia.ApiClient;

public sealed record PaginatedResultsCollageSearchResultResultsInner
{
    [JsonPropertyName("category")]
    public required CollageCategory Category { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLite CreatedBy { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("entries_amount")]
    public required long EntriesAmount { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("last_entry_at")]
    public required DateTimeOffset LastEntryAt { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("tags")]
    public required List<string> Tags { get; init; }

    [JsonPropertyName("cover")]
    public string? Cover { get; init; }
}
