namespace Arcadia.ApiClient;

public sealed record CollageLite
{
    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("cover")]
    public string? Cover { get; init; }
}
