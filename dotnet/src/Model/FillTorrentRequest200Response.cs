namespace Arcadia.ApiClient;

public sealed record FillTorrentRequest200Response
{
    [JsonPropertyName("data")]
    public required TorrentRequestFillResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
