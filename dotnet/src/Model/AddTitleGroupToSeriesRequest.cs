namespace Arcadia.ApiClient;

public sealed record AddTitleGroupToSeriesRequest
{
    [JsonPropertyName("series_id")]
    public required long SeriesId { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }
}
