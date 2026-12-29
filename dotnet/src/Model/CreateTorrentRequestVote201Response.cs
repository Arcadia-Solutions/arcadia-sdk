namespace Arcadia.ApiClient;

public sealed record CreateTorrentRequestVote201Response
{
    [JsonPropertyName("data")]
    public required TorrentRequestVote Data { get; init; }

    [JsonPropertyName("side_effects")]
    public required List<SideEffect> SideEffects { get; init; }
}
