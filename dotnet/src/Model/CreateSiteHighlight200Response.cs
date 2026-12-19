namespace Arcadia.ApiClient;

public sealed record CreateSiteHighlight200Response
{
    [JsonPropertyName("data")]
    public required SiteHighlight Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
