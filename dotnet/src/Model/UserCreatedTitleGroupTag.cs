namespace Arcadia.ApiClient;

public sealed record UserCreatedTitleGroupTag
{
    [JsonPropertyName("name")]
    public required string Name { get; init; }
}
