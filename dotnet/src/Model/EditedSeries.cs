namespace Arcadia.ApiClient;

public sealed record EditedSeries
{
    [JsonPropertyName("banners")]
    public required List<string> Banners { get; init; }

    [JsonPropertyName("covers")]
    public required List<string> Covers { get; init; }

    [JsonPropertyName("description")]
    public required string Description { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("tags")]
    public required List<string> Tags { get; init; }
}
