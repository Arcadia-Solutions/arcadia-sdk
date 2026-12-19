namespace Arcadia.ApiClient;

public sealed record EditedTitleGroupRating
{
    [JsonPropertyName("rating")]
    public required int Rating { get; init; }

    [JsonPropertyName("comment")]
    public string? Comment { get; init; }
}
