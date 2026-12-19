namespace Arcadia.ApiClient;

public sealed record SeriesLite
{
    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }
}
