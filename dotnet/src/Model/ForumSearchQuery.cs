namespace Arcadia.ApiClient;

public sealed record ForumSearchQuery
{
    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("thread_name")]
    public string? ThreadName { get; init; }
}
