namespace Arcadia.ApiClient;

public sealed record EditEmoji200Response
{
    [JsonPropertyName("data")]
    public required Emoji Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
