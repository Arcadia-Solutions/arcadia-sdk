namespace Arcadia.ApiClient;

public sealed record UserCreatedTitleGroupRating
{
    [JsonPropertyName("rating")]
    public required int Rating { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("comment")]
    public string? Comment { get; init; }
}
