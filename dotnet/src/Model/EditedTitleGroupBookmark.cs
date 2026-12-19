namespace Arcadia.ApiClient;

public sealed record EditedTitleGroupBookmark
{
    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("description")]
    public string? Description { get; init; }
}
