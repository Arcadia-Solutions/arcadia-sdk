namespace Arcadia.ApiClient;

public sealed record RehashTorrentsWithSourceTag200Response
{
    [JsonPropertyName("data")]
    public required RehashTorrentsResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
