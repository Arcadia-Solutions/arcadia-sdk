namespace Arcadia.ApiClient;

public sealed record GetForumThreadPostsQuery
{
    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("thread_id")]
    public required long ThreadId { get; init; }

    [JsonPropertyName("page")]
    public int? Page { get; init; }

    [JsonPropertyName("post_id")]
    public long? PostId { get; init; }
}
