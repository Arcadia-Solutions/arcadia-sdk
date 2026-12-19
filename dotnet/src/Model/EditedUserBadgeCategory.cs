namespace Arcadia.ApiClient;

public sealed record EditedUserBadgeCategory
{
    [JsonPropertyName("id")]
    public required int Id { get; init; }

    [JsonPropertyName("name")]
    public required string Name { get; init; }
}
