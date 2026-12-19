namespace Arcadia.ApiClient;

/// <summary>Query of the paginated list of every torrent request comment written by a user.</summary>
public sealed record UserTorrentRequestCommentSearchQuery
{
    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }
}
