namespace Arcadia.ApiClient;

public sealed record ResetPasskey200Response
{
    [JsonPropertyName("data")]
    public required ResetPasskeyResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
