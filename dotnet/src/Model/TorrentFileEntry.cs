namespace Arcadia.ApiClient;

public sealed record TorrentFileEntry
{
    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("size")]
    public required long Size { get; init; }
}
