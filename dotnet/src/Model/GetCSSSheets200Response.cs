namespace Arcadia.ApiClient;

public sealed record GetCSSSheets200Response
{
    [JsonPropertyName("data")]
    public required CssSheetsEnriched Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
