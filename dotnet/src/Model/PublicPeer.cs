namespace Arcadia.ApiClient;

public sealed record PublicPeer
{
    [JsonPropertyName("agent")]
    public required string Agent { get; init; }

    [JsonPropertyName("downloaded")]
    public required long Downloaded { get; init; }

    [JsonPropertyName("left")]
    public required long Left { get; init; }

    [JsonPropertyName("seeder")]
    public required bool Seeder { get; init; }

    [JsonPropertyName("uploaded")]
    public required long Uploaded { get; init; }

    [JsonPropertyName("user")]
    public required UserLite User { get; init; }

    [JsonPropertyName("ip")]
    public string? Ip { get; init; }

    [JsonPropertyName("port")]
    public int? Port { get; init; }
}
