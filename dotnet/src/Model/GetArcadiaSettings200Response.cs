namespace Arcadia.ApiClient;

public sealed record GetArcadiaSettings200Response
{
    [JsonPropertyName("data")]
    public required ArcadiaSettings Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
