namespace Arcadia.ApiClient;

public sealed record EditedArtist
{
    [JsonPropertyName("aliases")]
    public required List<string> Aliases { get; init; }

    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("external_links")]
    public required List<string> ExternalLinks { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("pictures")]
    public required List<string> Pictures { get; init; }
}
