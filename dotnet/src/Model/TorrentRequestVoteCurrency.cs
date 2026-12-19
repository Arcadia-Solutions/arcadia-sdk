namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<TorrentRequestVoteCurrency>))]
public enum TorrentRequestVoteCurrency
{
    [JsonStringEnumMemberName("upload")]
    Upload,
    [JsonStringEnumMemberName("bonus_points")]
    BonusPoints,
}
