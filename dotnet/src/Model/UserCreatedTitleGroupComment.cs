namespace Arcadia.ApiClient;

public sealed record UserCreatedTitleGroupComment
{
    [JsonPropertyName("content")]
    public required string Content { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("answers_to_comment_id")]
    public long? AnswersToCommentId { get; init; }

    [JsonPropertyName("refers_to_torrent_id")]
    public int? RefersToTorrentId { get; init; }
}
