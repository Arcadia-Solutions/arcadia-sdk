namespace Arcadia.ApiClient;

/// <summary>A torrent request comment displayed outside of its torrent request: it carries the title group the request was made for.</summary>
public sealed record PaginatedResultsTorrentRequestCommentWithLocationResultsInner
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

    [JsonPropertyName("torrent_request_id")]
    public required long TorrentRequestId { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("title_group_name")]
    public required string TitleGroupName { get; init; }
}
