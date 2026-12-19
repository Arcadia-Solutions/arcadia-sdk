namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<Source>))]
public enum Source
{
    [JsonStringEnumMemberName("CD")]
    CD,
    [JsonStringEnumMemberName("Vinyl")]
    Vinyl,
    [JsonStringEnumMemberName("Web")]
    Web,
    [JsonStringEnumMemberName("Soundboard")]
    Soundboard,
    [JsonStringEnumMemberName("SACD")]
    SACD,
    [JsonStringEnumMemberName("DAT")]
    DAT,
    [JsonStringEnumMemberName("Cassette")]
    Cassette,
    [JsonStringEnumMemberName("Blu-Ray")]
    BluRay,
    [JsonStringEnumMemberName("LaserDisc")]
    LaserDisc,
    [JsonStringEnumMemberName("HD-DVD")]
    HDDVD,
    [JsonStringEnumMemberName("HDTV")]
    HDTV,
    [JsonStringEnumMemberName("PDTV")]
    PDTV,
    [JsonStringEnumMemberName("TV")]
    TV,
    [JsonStringEnumMemberName("VHS")]
    VHS,
    [JsonStringEnumMemberName("Mixed")]
    Mixed,
    [JsonStringEnumMemberName("Physical Book")]
    PhysicalBook,
    [JsonStringEnumMemberName("DVD")]
    DVD,
    [JsonStringEnumMemberName("Unknown")]
    Unknown,
}
