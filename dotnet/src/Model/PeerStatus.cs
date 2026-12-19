namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<PeerStatus>))]
public enum PeerStatus
{
    [JsonStringEnumMemberName("seeding")]
    Seeding,
    [JsonStringEnumMemberName("leeching")]
    Leeching,
    [JsonStringEnumMemberName("snatched")]
    Snatched,
    [JsonStringEnumMemberName("grabbed")]
    Grabbed,
}
