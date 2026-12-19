namespace Arcadia.ApiClient;

public sealed record PaginatedResultsForumSearchResultResultsInner
{
    [JsonPropertyName("category_id")]
    public required int CategoryId { get; init; }

    [JsonPropertyName("category_name")]
    public required string CategoryName { get; init; }

    [JsonPropertyName("post")]
    public required string Post { get; init; }

    [JsonPropertyName("post_created_at")]
    public required DateTimeOffset PostCreatedAt { get; init; }

    [JsonPropertyName("post_created_by_id")]
    public required int PostCreatedById { get; init; }

    [JsonPropertyName("post_created_by_username")]
    public required string PostCreatedByUsername { get; init; }

    [JsonPropertyName("post_id")]
    public required long PostId { get; init; }

    [JsonPropertyName("sub_category_id")]
    public required int SubCategoryId { get; init; }

    [JsonPropertyName("sub_category_name")]
    public required string SubCategoryName { get; init; }

    [JsonPropertyName("thread_id")]
    public required long ThreadId { get; init; }

    [JsonPropertyName("thread_name")]
    public required string ThreadName { get; init; }
}
