namespace Arcadia.ApiClient;

public sealed record DeleteCollageEntriesQuery
{
    [JsonPropertyName("collage_id")]
    public required long CollageId { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }
}
