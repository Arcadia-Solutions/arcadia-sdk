namespace Arcadia.ApiClient;

public sealed record CssSheet
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("css")]
    public required string Css { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("preview_image_url")]
    public required string PreviewImageUrl { get; init; }
}
