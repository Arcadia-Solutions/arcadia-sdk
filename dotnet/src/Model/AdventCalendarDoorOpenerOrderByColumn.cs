namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<AdventCalendarDoorOpenerOrderByColumn>))]
public enum AdventCalendarDoorOpenerOrderByColumn
{
    [JsonStringEnumMemberName("opened_at")]
    OpenedAt,
    [JsonStringEnumMemberName("username")]
    Username,
    [JsonStringEnumMemberName("upload")]
    Upload,
    [JsonStringEnumMemberName("download_removed")]
    DownloadRemoved,
    [JsonStringEnumMemberName("freeleech_tokens")]
    FreeleechTokens,
    [JsonStringEnumMemberName("invitations")]
    Invitations,
    [JsonStringEnumMemberName("bonus_points")]
    BonusPoints,
}
