namespace Arcadia.ApiClient;

public sealed record GetUser200Response
{
    [JsonPropertyName("data")]
    public required PublicProfile Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
