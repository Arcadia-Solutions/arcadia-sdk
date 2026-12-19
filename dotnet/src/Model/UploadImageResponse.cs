namespace Arcadia.ApiClient;

public sealed record UploadImageResponse
{
    [JsonPropertyName("url")]
    public required string Url { get; init; }
}
