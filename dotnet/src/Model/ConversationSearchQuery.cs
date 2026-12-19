namespace Arcadia.ApiClient;

public sealed record ConversationSearchQuery
{
    [JsonPropertyName("all_conversations")]
    public required bool AllConversations { get; init; }

    [JsonPropertyName("order_by_column")]
    public required ConversationSearchOrderByColumn OrderByColumn { get; init; }

    [JsonPropertyName("order_by_direction")]
    public required OrderByDirection OrderByDirection { get; init; }

    [JsonPropertyName("page")]
    public required int Page { get; init; }

    [JsonPropertyName("page_size")]
    public required int PageSize { get; init; }

    [JsonPropertyName("search_titles_only")]
    public required bool SearchTitlesOnly { get; init; }

    [JsonPropertyName("search_term")]
    public string? SearchTerm { get; init; }

    [JsonPropertyName("user_id")]
    public int? UserId { get; init; }
}
