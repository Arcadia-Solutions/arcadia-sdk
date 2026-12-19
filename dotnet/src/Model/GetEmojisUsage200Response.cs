namespace Arcadia.ApiClient;

public sealed record GetEmojisUsage200Response
{
    [JsonPropertyName("data")]
    public required List<EmojiUsage> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
