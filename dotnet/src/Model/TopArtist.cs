namespace Arcadia.ApiClient;

public sealed record TopArtist
{
    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    /// <summary>in the period of the top</summary>
    [JsonPropertyName("snatches")]
    public required long Snatches { get; init; }

    [JsonPropertyName("picture")]
    public string? Picture { get; init; }
}
