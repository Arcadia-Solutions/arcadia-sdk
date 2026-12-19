namespace Arcadia.ApiClient;

public sealed record ListSiteHighlights200Response
{
    [JsonPropertyName("data")]
    public required List<SiteHighlight> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
