namespace Arcadia.ApiClient;

public sealed record GetEmojis200Response
{
    [JsonPropertyName("data")]
    public required List<Emoji> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
