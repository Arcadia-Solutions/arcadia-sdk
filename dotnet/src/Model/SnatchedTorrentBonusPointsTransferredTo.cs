namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<SnatchedTorrentBonusPointsTransferredTo>))]
public enum SnatchedTorrentBonusPointsTransferredTo
{
    [JsonStringEnumMemberName("uploader")]
    Uploader,
    [JsonStringEnumMemberName("current_seeders")]
    CurrentSeeders,
}
