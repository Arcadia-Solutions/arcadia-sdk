namespace Arcadia.ApiClient;

public sealed record ArtistLite
{
    [JsonPropertyName("aliases")]
    public required List<string> Aliases { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("pictures")]
    public required List<string> Pictures { get; init; }
}
