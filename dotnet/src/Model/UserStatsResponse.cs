namespace Arcadia.ApiClient;

public sealed record UserStatsResponse
{
    /// <summary>users repartition per country, from their registration ip</summary>
    [JsonPropertyName("countries")]
    public required List<CountryStatsDataPoint> Countries { get; init; }

    /// <summary>registrations per period</summary>
    [JsonPropertyName("data")]
    public required List<UserStatsDataPoint> Data { get; init; }

    /// <summary>users that registered during the period</summary>
    [JsonPropertyName("new_users")]
    public required long NewUsers { get; init; }

    /// <summary>torrent clients repartition</summary>
    [JsonPropertyName("torrent_clients")]
    public required List<TorrentClientStatsDataPoint> TorrentClients { get; init; }
}
