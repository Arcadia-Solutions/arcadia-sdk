namespace Arcadia.ApiClient;

public sealed record UserCreatedAPIKey
{
    [JsonPropertyName("name")]
    public required string Name { get; init; }

    [JsonPropertyName("scopes")]
    public required List<APIKeyScope> Scopes { get; init; }
}
