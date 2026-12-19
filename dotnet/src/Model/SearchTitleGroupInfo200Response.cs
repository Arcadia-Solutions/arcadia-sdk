namespace Arcadia.ApiClient;

public sealed record SearchTitleGroupInfo200Response
{
    [JsonPropertyName("data")]
    public required List<TitleGroupLite> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
