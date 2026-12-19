namespace Arcadia.ApiClient;

public sealed record NotificationTitleGroupComment
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("read_status")]
    public required bool ReadStatus { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("title_group_name")]
    public required string TitleGroupName { get; init; }

    /// <summary>exactly one of the comment and the rating is set</summary>
    [JsonPropertyName("title_group_comment_id")]
    public long? TitleGroupCommentId { get; init; }

    [JsonPropertyName("title_group_rating_id")]
    public long? TitleGroupRatingId { get; init; }
}
