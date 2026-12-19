namespace Arcadia.ApiClient;

public sealed record AffiliatedArtistLite
{
    [JsonPropertyName("artist_id")]
    public required long ArtistId { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }
}
