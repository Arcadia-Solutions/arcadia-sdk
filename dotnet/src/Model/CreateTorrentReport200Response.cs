namespace Arcadia.ApiClient;

public sealed record CreateTorrentReport200Response
{
    [JsonPropertyName("data")]
    public required TorrentReport Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
