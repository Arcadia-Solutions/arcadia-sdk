namespace Arcadia.ApiClient;

[JsonConverter(typeof(JsonStringEnumConverter<VideoResolution>))]
public enum VideoResolution
{
    [JsonStringEnumMemberName("NTSC")]
    NTSC,
    [JsonStringEnumMemberName("PAL")]
    PAL,
    [JsonStringEnumMemberName("Other")]
    Other,
    [JsonStringEnumMemberName("360p")]
    _360p,
    [JsonStringEnumMemberName("480p")]
    _480p,
    [JsonStringEnumMemberName("480i")]
    _480i,
    [JsonStringEnumMemberName("576i")]
    _576i,
    [JsonStringEnumMemberName("576p")]
    _576p,
    [JsonStringEnumMemberName("720p")]
    _720p,
    [JsonStringEnumMemberName("1080p")]
    _1080p,
    [JsonStringEnumMemberName("1080i")]
    _1080i,
    [JsonStringEnumMemberName("1440p")]
    _1440p,
    [JsonStringEnumMemberName("2160p")]
    _2160p,
    [JsonStringEnumMemberName("4320p")]
    _4320p,
}
