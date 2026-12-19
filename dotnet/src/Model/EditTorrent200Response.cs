namespace Arcadia.ApiClient;

public sealed record EditTorrent200Response
{
    [JsonPropertyName("data")]
    public required Torrent Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
