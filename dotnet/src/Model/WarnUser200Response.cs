namespace Arcadia.ApiClient;

public sealed record WarnUser200Response
{
    [JsonPropertyName("data")]
    public required UserWarning Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
