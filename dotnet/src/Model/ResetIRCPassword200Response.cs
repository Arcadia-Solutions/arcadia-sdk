namespace Arcadia.ApiClient;

public sealed record ResetIRCPassword200Response
{
    [JsonPropertyName("data")]
    public required IrcAccountResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
