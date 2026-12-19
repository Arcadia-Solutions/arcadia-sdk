namespace Arcadia.ApiClient;

/// <summary>A title group comment displayed outside of its title group: it carries the title group it was written on.</summary>
public sealed record PaginatedResultsTitleGroupCommentWithLocationResultsInner
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }

    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by")]
    public required UserLiteAvatar CreatedBy { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("locked")]
    public required bool Locked { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }

    [JsonPropertyName("title_group_name")]
    public required string TitleGroupName { get; init; }

    [JsonPropertyName("answers_to_comment_id")]
    public long? AnswersToCommentId { get; init; }

    /// <summary>the rating the author gave to the title group, if they rated it</summary>
    [JsonPropertyName("author_rating")]
    public int? AuthorRating { get; init; }

    [JsonPropertyName("refers_to_torrent_id")]
    public int? RefersToTorrentId { get; init; }
}
