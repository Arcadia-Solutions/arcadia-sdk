namespace Arcadia.ApiClient;

public sealed record GetTorrentStats200Response
{
    [JsonPropertyName("data")]
    public required TorrentStatsResponse Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
