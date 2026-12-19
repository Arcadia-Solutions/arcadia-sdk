namespace Arcadia.ApiClient;

public sealed record EditCSSSheet200Response
{
    [JsonPropertyName("data")]
    public required CssSheet Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
