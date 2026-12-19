namespace Arcadia.ApiClient;

/// <summary>An API key right after its creation, the only time its value is known to the user.</summary>
public sealed record CreatedAPIKey
{
    [JsonPropertyName("api_key")]
    public required APIKey ApiKey { get; init; }

    [JsonPropertyName("value")]
    public required string Value { get; init; }
}
