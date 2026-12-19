namespace Arcadia.ApiClient;

public sealed record GetAPIKeys200Response
{
    [JsonPropertyName("data")]
    public required List<APIKey> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
