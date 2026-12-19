namespace Arcadia.ApiClient;

public sealed record DeleteCollageQuery
{
    [JsonPropertyName("collage_id")]
    public required long CollageId { get; init; }
}
