namespace Arcadia.ApiClient;

public sealed record ForumCategory
{
    [JsonPropertyName("created_at")]
    public required DateTimeOffset CreatedAt { get; init; }

    [JsonPropertyName("created_by_id")]
    public required int CreatedById { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("sort_order")]
    public required int SortOrder { get; init; }

    /// <summary>only users of this class or of a class promoted from it see the category, every class when null</summary>
    [JsonPropertyName("minimum_user_class_name")]
    public string? MinimumUserClassName { get; init; }
}
