namespace Arcadia.ApiClient;

public sealed record PaginatedResultsTitleGroupCommentSearchResultResultsInner
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLite CreatedBy { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("title_group_name")]
    public required string TitleGroupName { get; init; }
}
