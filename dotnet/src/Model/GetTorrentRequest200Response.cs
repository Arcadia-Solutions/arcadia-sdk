namespace Arcadia.ApiClient;

public sealed record GetTorrentRequest200Response
{
    [JsonPropertyName("data")]
    public required TorrentRequestAndAssociatedData Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
