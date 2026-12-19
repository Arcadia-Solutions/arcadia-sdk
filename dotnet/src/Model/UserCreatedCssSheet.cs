namespace Arcadia.ApiClient;

public sealed record UserCreatedCssSheet
{
    [JsonPropertyName("css")]
    public required string Css { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("preview_image_url")]
    public required string PreviewImageUrl { get; init; }
}
