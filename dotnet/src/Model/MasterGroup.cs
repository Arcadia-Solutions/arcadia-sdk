namespace Arcadia.ApiClient;

public sealed record MasterGroup
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    /// <summary>the links shared by all the title groups of the master group</summary>
    [JsonPropertyName("external_links")]
    public required List<string> ExternalLinks { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }

    [JsonPropertyName("name")]
    public string? Name { get; init; }
}
