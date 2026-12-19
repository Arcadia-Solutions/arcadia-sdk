namespace Arcadia.ApiClient;

public sealed record NotificationTorrentRequestComment
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("read_status")]
    public required bool ReadStatus { get; init; }

    [JsonPropertyName("title_group_name")]
    public required string TitleGroupName { get; init; }

    [JsonPropertyName("torrent_request_comment_id")]
    public required long TorrentRequestCommentId { get; init; }

    [JsonPropertyName("torrent_request_id")]
    public required long TorrentRequestId { get; init; }
}
