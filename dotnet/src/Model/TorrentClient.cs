namespace Arcadia.ApiClient;

public sealed record TorrentClient
{
    [JsonPropertyName("agent")]
    public required string Agent { get; init; }

    [JsonPropertyName("first_seen_at")]
    public required DateTimeOffset FirstSeenAt { get; init; }

    [JsonPropertyName("ip")]
    public required string Ip { get; init; }

    [JsonPropertyName("last_seen_at")]
    public required DateTimeOffset LastSeenAt { get; init; }

    [JsonPropertyName("port")]
    public required int Port { get; init; }

    [JsonPropertyName("real_downloaded")]
    public required long RealDownloaded { get; init; }

    [JsonPropertyName("real_uploaded")]
    public required long RealUploaded { get; init; }
}
