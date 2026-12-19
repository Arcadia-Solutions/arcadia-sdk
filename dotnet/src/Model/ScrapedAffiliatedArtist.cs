namespace Arcadia.ApiClient;

/// <summary>An artist as returned by a scraper, before it has been created in the database.</summary>
public sealed record ScrapedAffiliatedArtist
{
    [JsonPropertyName("aliases")]
    public required List<string> Aliases { get; init; }

    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("pictures")]
    public required List<string> Pictures { get; init; }

    [JsonPropertyName("roles")]
    public required List<ArtistRole> Roles { get; init; }

    [JsonPropertyName("external_links")]
    public List<string>? ExternalLinks { get; init; }

    [JsonPropertyName("nickname")]
    public string? Nickname { get; init; }
}
