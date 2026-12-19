namespace Arcadia.ApiClient;

public sealed record CreateTorrentRequest200Response
{
    [JsonPropertyName("data")]
    public required TorrentRequest Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
