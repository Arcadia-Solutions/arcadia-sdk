namespace Arcadia.ApiClient;

/// <summary>a collage containing a given title group, with the user who added it there</summary>
public sealed record TitleGroupCollage
{
    [JsonPropertyName("added_by")]
    public required UserLite AddedBy { get; init; }

    [JsonPropertyName("category")]
    public required CollageCategory Category { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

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
