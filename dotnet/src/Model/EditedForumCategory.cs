namespace Arcadia.ApiClient;

public sealed record EditedForumCategory
{
    [JsonPropertyName("allowed_user_ids")]
    public required List<int> AllowedUserIds { get; init; }

    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("minimum_user_class_name")]
    public string? MinimumUserClassName { get; init; }
}
