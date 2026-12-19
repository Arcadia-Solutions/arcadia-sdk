namespace Arcadia.ApiClient;

public sealed record DeleteArtistQuery
{
    [JsonPropertyName("artist_id")]
    public required long ArtistId { get; init; }
}
