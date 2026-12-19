namespace Arcadia.ApiClient;

public sealed record TorrentRequestUnfillHierarchy
{
    [JsonPropertyName("filled_at")]
    public required DateTimeOffset FilledAt { get; init; }

    [JsonPropertyName("filled_by_torrent_id")]
    public required int FilledByTorrentId { get; init; }

    [JsonPropertyName("filled_by_user")]
    public required UserLite FilledByUser { get; init; }

    [JsonPropertyName("id")]
    public required long Id { get; init; }

    [JsonPropertyName("reason")]
    public required string Reason { get; init; }

    [JsonPropertyName("unfilled_at")]
    public required DateTimeOffset UnfilledAt { get; init; }

    [JsonPropertyName("unfilled_by")]
    public required UserLite UnfilledBy { get; init; }
}
