namespace Arcadia.ApiClient;

public sealed record MasterGroupEntry
{
    [JsonPropertyName("content_type")]
    public required ContentType ContentType { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("platform")]
    public Platform? Platform { get; init; }
}
