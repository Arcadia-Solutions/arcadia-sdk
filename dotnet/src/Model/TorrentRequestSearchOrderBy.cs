namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<TorrentRequestSearchOrderBy>))]
public enum TorrentRequestSearchOrderBy
{
    [JsonStringEnumMemberName("upload")]
    Upload,
    [JsonStringEnumMemberName("bonus_points")]
    BonusPoints,
    [JsonStringEnumMemberName("voters")]
    Voters,
    [JsonStringEnumMemberName("created_at")]
    CreatedAt,
    [JsonStringEnumMemberName("requested_by")]
    RequestedBy,
    [JsonStringEnumMemberName("filled_at")]
    FilledAt,
    [JsonStringEnumMemberName("filled_by")]
    FilledBy,
}
