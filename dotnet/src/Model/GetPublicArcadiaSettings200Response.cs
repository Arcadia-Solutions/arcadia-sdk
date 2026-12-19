namespace Arcadia.ApiClient;

public sealed record GetPublicArcadiaSettings200Response
{
    [JsonPropertyName("data")]
    public required PublicArcadiaSettings Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
