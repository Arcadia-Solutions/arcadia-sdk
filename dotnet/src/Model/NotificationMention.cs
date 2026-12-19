namespace Arcadia.ApiClient;

/// <summary>An @username in a forum post or a comment</summary>
public sealed record NotificationMention
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("mentioned_by")]
    public required UserLite MentionedBy { get; init; }

    /// <summary>the forum thread's name, or the title group's name for comments</summary>
    [JsonPropertyName("parent_name")]
    public required string ParentName { get; init; }

    [JsonPropertyName("read_status")]
    public required bool ReadStatus { get; init; }

    /// <summary>exactly one of the forum post, title group comment and torrent request comment is set, along with its parent's id</summary>
    [JsonPropertyName("forum_post_id")]
    public long? ForumPostId { get; init; }

    [JsonPropertyName("forum_thread_id")]
    public long? ForumThreadId { get; init; }

    [JsonPropertyName("title_group_comment_id")]
    public long? TitleGroupCommentId { get; init; }

    [JsonPropertyName("title_group_id")]
    public int? TitleGroupId { get; init; }

    [JsonPropertyName("torrent_request_comment_id")]
    public long? TorrentRequestCommentId { get; init; }

    [JsonPropertyName("torrent_request_id")]
    public long? TorrentRequestId { get; init; }
}
