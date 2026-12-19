namespace Arcadia.ApiClient;

public sealed record UserCreatedUserBadgeCategory
{
    [JsonPropertyName("name")]
    public required string Name { get; init; }
}
