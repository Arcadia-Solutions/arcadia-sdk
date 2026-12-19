namespace Arcadia.ApiClient;

public sealed record GetTorrentPeers200Response
{
    [JsonPropertyName("data")]
    public required List<PublicPeer> Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
