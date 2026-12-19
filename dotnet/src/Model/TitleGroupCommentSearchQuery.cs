namespace Arcadia.ApiClient;

public sealed record TitleGroupCommentSearchQuery
{
    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("content")]
    public string? Content { get; init; }
}
