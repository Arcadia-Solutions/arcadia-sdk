namespace Arcadia.ApiClient;

public sealed record GetTopTitleGroups200Response
{
    [JsonPropertyName("data")]
    public required List<TopTitleGroup> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
