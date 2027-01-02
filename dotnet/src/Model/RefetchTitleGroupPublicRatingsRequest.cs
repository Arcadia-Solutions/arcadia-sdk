namespace Arcadia.ApiClient;

public sealed record RefetchTitleGroupPublicRatingsRequest
{
    /// <summary>the links of the title group, or of its master group, to refetch the ratings of, the others are ignored</summary>
    [JsonPropertyName("external_links")]
    public required List<string> ExternalLinks { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }
}
