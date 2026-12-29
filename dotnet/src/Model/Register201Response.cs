namespace Arcadia.ApiClient;

public sealed record Register201Response
{
    [JsonPropertyName("data")]
    public required RegisteredUser Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
