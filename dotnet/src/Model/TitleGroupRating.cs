namespace Arcadia.ApiClient;

/// <summary>A user's rating (percentage from 0 to 100) of a title group, optionally explained by a BBCode comment. A user has at most one per title group.</summary>
public sealed record TitleGroupRating
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("rating")]
    public required int Rating { get; init; }

    [JsonPropertyName("title_group_id")]
    public required int TitleGroupId { get; init; }

    [JsonPropertyName("updated_at")]
    public required DateTimeOffset UpdatedAt { get; init; }

    [JsonPropertyName("user_id")]
    public required int UserId { get; init; }

    [JsonPropertyName("comment")]
    public string? Comment { get; init; }
}
