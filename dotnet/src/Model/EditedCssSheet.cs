namespace Arcadia.ApiClient;

public sealed record EditedCssSheet
{
    [JsonPropertyName("css")]
    public required string Css { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("old_name")]
    public required string OldName { get; init; }

    [JsonPropertyName("preview_image_url")]
    public required string PreviewImageUrl { get; init; }
}
