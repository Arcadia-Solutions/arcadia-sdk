namespace Arcadia.ApiClient;

public sealed record BuyUploadRequest
{
    [JsonPropertyName("bytes")]
    public required long Bytes { get; init; }
}
