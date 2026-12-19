namespace Arcadia.ApiClient;

public sealed record ExternalSource
{
    [JsonPropertyName("id")]
    public required string Id { get; init; }

    [JsonPropertyName("placeholder")]
    public required string Placeholder { get; init; }

    /// <summary>The websites the source accepts links from, each with the content types it supports. The interface shows the input for any content type supported by at least one of them, and lists them next to it once the source holds more than one.</summary>
    [JsonPropertyName("sources")]
    public required Dictionary<string, List<ContentType>> Sources { get; init; }
}
