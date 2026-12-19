namespace Arcadia.ApiClient;

public sealed record GetExternalSourceData200Response
{
    [JsonPropertyName("data")]
    public required ExternalDBData Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
